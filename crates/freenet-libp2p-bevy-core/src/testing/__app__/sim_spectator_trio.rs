use crate::identity;
use crate::p2p;
use crate::peers;
use crate::replica_sync;
use crate::spectator;
use crate::testing;

#[must_use]
pub fn sim_spectator_trio() -> Option<(
    testing::sim::Net<u8>,
    identity::Peer,
    identity::Peer,
    identity::Peer,
    identity::ZoneName,
    p2p::HistoryKeyPrefix,
)> {
    let game = identity::GameId::from("game-spectator");
    let zone = identity::ZoneName::from("zone-spectator");
    let player = testing::peer("player", &[]);
    let first = testing::peer("spectator-first", &[]);
    let second = testing::peer("spectator-second", &[]);
    let mut net = testing::sim::Net::<u8>::new(game.clone());
    net.add_peer_with(player.clone(), testing::TestApp::new().into(), |app| {
        app.add_plugins(
            replica_sync::SyncPlugin::<testing::KeyValueMap>::new(game.clone())
                .with_anti_entropy_config(None)
                .with_history_config(Some(testing::history_config())),
        );
        app.add_plugins(spectator::SpectatorPlugin::<testing::KeyValueMap>::new(
            game.clone(),
        ));
    });
    for spectator in [&first, &second] {
        net.add_peer_with(spectator.clone(), testing::TestApp::new().into(), |app| {
            app.add_plugins(
                replica_sync::SyncPlugin::<testing::KeyValueMap>::new(game.clone())
                    .with_anti_entropy_config(None)
                    .with_history_config(None),
            );
            app.add_plugins(spectator::SpectatorPlugin::<testing::KeyValueMap>::new(
                game.clone(),
            ));
        });
    }
    let is_ready = net.run_until(10, |net| {
        net.app(&player.id).and_then(testing::ready_peer).is_some()
            && net.app(&first.id).and_then(testing::ready_peer).is_some()
            && net.app(&second.id).and_then(testing::ready_peer).is_some()
    });
    if !is_ready {
        return None;
    }
    for spectator in [&first, &second] {
        net.app_mut(&spectator.id)?
            .world_mut()
            .spawn((peers::Peer::from(spectator.id.clone()), peers::Me));
        {
            let app = net.app_mut(&spectator.id)?;
            let mut link = app.world_mut().resource_mut::<p2p::Link<u8>>();
            link.send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(
                player.clone(),
            )));
            link.send(p2p::Command::Net(p2p::NetCommand::Dial(player.clone())));
        }
        {
            net.app_mut(&player.id)?
                .world_mut()
                .resource_mut::<p2p::Link<u8>>()
                .send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(
                    spectator.clone(),
                )));
        }
    }
    let is_connected = net.run_until(10, |net| {
        net.router.router.is_connected(&player.id, &first.id)
            && net.router.router.is_connected(&player.id, &second.id)
    });
    if !is_connected {
        return None;
    }
    let prefix = p2p::HistoryKeyPrefix::new(&game, &zone, net.clock);
    let player_app = net.app_mut(&player.id)?;
    testing::join_player(player_app, &zone, &prefix);
    player_app
        .world_mut()
        .resource_mut::<testing::KeyValueMap>()
        .entries
        .insert(1, 10);
    Some((net, player, first, second, zone, prefix))
}

// no test_usage necessary
