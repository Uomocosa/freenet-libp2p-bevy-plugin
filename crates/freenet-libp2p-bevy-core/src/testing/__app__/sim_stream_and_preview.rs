use crate::identity;
use crate::p2p;
use crate::peers;
use crate::replica_sync;
use crate::spectator;
use crate::testing;

type SimStreamAndPreview = (
    testing::sim::Net<u8>,
    identity::Peer,
    identity::Peer,
    identity::Peer,
    identity::ZoneName,
    p2p::HistoryKeyPrefix,
    identity::ZoneName,
    p2p::HistoryKeyPrefix,
);

#[rustfmt::skip]
#[must_use]
pub fn sim_stream_and_preview() -> Option<SimStreamAndPreview> {
    let game = identity::GameId::from("game-spectator");
    let stream_zone = identity::ZoneName::from("zone-spectator");
    let preview_zone = identity::ZoneName::from("zone-preview");
    let stream_player = testing::peer("player-stream", &[]);
    let preview_player = testing::peer("player-preview", &[]);
    let spectator = testing::peer("spectator", &[]);
    let mut net = testing::sim::Net::<u8>::new(game.clone());
    for player in [&stream_player, &preview_player] {
        net.add_peer_with(player.clone(), testing::TestApp::new().into(), |app| {
            app.add_plugins(replica_sync::SyncPlugin::<testing::KeyValueMap>::new(game.clone()).with_anti_entropy_config(None).with_history_config(Some(testing::history_config())));
            app.add_plugins(spectator::SpectatorPlugin::<testing::KeyValueMap>::new(game.clone()));
        });
    }
    net.add_peer_with(spectator.clone(), testing::TestApp::new().into(), |app| {
        app.add_plugins(replica_sync::SyncPlugin::<testing::KeyValueMap>::new(game.clone()).with_anti_entropy_config(None).with_history_config(None));
        app.add_plugins(spectator::SpectatorPlugin::<testing::KeyValueMap>::new(game.clone()));
    });
    let is_ready = net.run_until(10, |net| {
        net.app(&stream_player.id).and_then(testing::ready_peer).is_some()
            && net.app(&preview_player.id).and_then(testing::ready_peer).is_some()
            && net.app(&spectator.id).and_then(testing::ready_peer).is_some()
    });
    if !is_ready { return None; }
    net.app_mut(&spectator.id)?.world_mut().spawn((peers::Peer::from(spectator.id.clone()), peers::Me));
    for player in [&stream_player, &preview_player] {
        let app = net.app_mut(&spectator.id)?;
        let mut link = app.world_mut().resource_mut::<p2p::Link<u8>>();
        link.send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(player.clone())));
        link.send(p2p::Command::Net(p2p::NetCommand::Dial(player.clone())));
        net.app_mut(&player.id)?.world_mut().resource_mut::<p2p::Link<u8>>().send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(spectator.clone())));
    }
    let is_connected = net.run_until(10, |net| {
        net.router.router.is_connected(&stream_player.id, &spectator.id)
            && net.router.router.is_connected(&preview_player.id, &spectator.id)
    });
    if !is_connected { return None; }
    let stream_prefix = p2p::HistoryKeyPrefix::new(&game, &stream_zone, net.clock);
    let preview_prefix = p2p::HistoryKeyPrefix::new(&game, &preview_zone, net.clock);
    for (player, zone, prefix) in [(&stream_player, &stream_zone, &stream_prefix), (&preview_player, &preview_zone, &preview_prefix)] {
        let app = net.app_mut(&player.id)?;
        testing::join_player(app, zone, prefix);
        app.world_mut().resource_mut::<testing::KeyValueMap>().entries.insert(1, 10);
    }
    if !testing::wait_for_sim_history(&mut net, &stream_player, &stream_prefix, 200) { return None; }
    if !testing::wait_for_sim_history(&mut net, &preview_player, &preview_prefix, 200) { return None; }
    Some((net, stream_player, spectator, preview_player, stream_zone, stream_prefix, preview_zone, preview_prefix))
}

// no test_usage necessary
