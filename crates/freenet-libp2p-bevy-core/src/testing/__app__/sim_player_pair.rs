use crate::identity;
use crate::p2p;
use crate::replica_sync;
use crate::testing;

#[must_use]
pub fn sim_player_pair() -> Option<(
    testing::sim::Net<u8>,
    identity::Peer,
    identity::Peer,
    identity::ZoneName,
    p2p::HistoryKeyPrefix,
)> {
    let game = identity::GameId::from("game-sync");
    let zone = identity::ZoneName::from("zone-sync");
    let a = testing::peer("a", &[]);
    let b = testing::peer("b", &[]);
    let mut net = testing::sim::Net::<u8>::new(game.clone());
    net.add_peer_with(a.clone(), testing::TestApp::new().into(), |app| {
        app.add_plugins(
            replica_sync::SyncPlugin::<testing::KeyValueMap>::new(game.clone())
                .with_anti_entropy_config(Some(replica_sync::AntiEntropyConfig::default()))
                .with_history_config(None),
        );
    });
    net.add_peer_with(b.clone(), testing::TestApp::new().into(), |app| {
        app.add_plugins(
            replica_sync::SyncPlugin::<testing::KeyValueMap>::new(game.clone())
                .with_anti_entropy_config(Some(replica_sync::AntiEntropyConfig::default()))
                .with_history_config(None),
        );
    });
    let is_ready = net.run_until(10, |net| {
        net.app(&a.id).and_then(testing::ready_peer).is_some()
            && net.app(&b.id).and_then(testing::ready_peer).is_some()
    });
    if !is_ready {
        return None;
    }
    {
        let app = net.app_mut(&a.id)?;
        let mut link = app.world_mut().resource_mut::<p2p::Link<u8>>();
        link.send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(
            b.clone(),
        )));
        link.send(p2p::Command::Net(p2p::NetCommand::Dial(b.clone())));
    }
    {
        net.app_mut(&b.id)?
            .world_mut()
            .resource_mut::<p2p::Link<u8>>()
            .send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(
                a.clone(),
            )));
    }
    let is_connected = net.run_until(10, |net| net.router.router.is_connected(&a.id, &b.id));
    if !is_connected {
        return None;
    }
    let prefix = p2p::HistoryKeyPrefix::new(&game, &zone, net.clock);
    let a_app = net.app_mut(&a.id)?;
    testing::join_player(a_app, &zone, &prefix);
    let b_app = net.app_mut(&b.id)?;
    testing::join_player(b_app, &zone, &prefix);
    let topic = identity::Topic::from_replica_sync(&game, &zone);
    let is_synced = net.run_until(20, |net| {
        let both_ready = [&a.id, &b.id].iter().all(|id| {
            net.app(id).is_some_and(|app| {
                app.world()
                    .get_resource::<replica_sync::bevy_systems::SyncState<testing::KeyValueOp>>()
                    .is_some_and(|s| s.phase == replica_sync::state_machine::Phase::Ready)
            })
        });
        let both_subscribed = [&a.id, &b.id].iter().all(|id| {
            net.router
                .router
                .subscribed_topics
                .get(id)
                .is_some_and(|topics| topics.contains(&topic))
        });
        both_ready && both_subscribed
    });
    if !is_synced {
        return None;
    }
    Some((net, a, b, zone, prefix))
}

// no test_usage necessary
