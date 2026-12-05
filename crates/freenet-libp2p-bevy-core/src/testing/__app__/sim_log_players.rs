use crate::identity;
use crate::p2p;
use crate::replica_sync;
use crate::testing;

#[must_use]
pub fn sim_log_players(
    n: usize,
) -> Option<(
    testing::sim::Net<u8>,
    Vec<identity::Peer>,
    identity::ZoneName,
)> {
    let game = identity::GameId::from("game-log");
    let zone = identity::ZoneName::from("zone-log");
    let mut peers = Vec::new();
    for index in 0..n {
        peers.push(testing::peer(&format!("p{index}"), &[]));
    }
    let mut net = testing::sim::Net::<u8>::new(game.clone());
    for peer in &peers {
        net.add_peer_with(peer.clone(), testing::TestApp::new().into(), |app| {
            app.add_plugins(
                replica_sync::SyncPlugin::<replica_sync::OpLog<u32>>::new(game.clone())
                    .with_anti_entropy_config(Some(replica_sync::AntiEntropyConfig::default()))
                    .with_history_config(None),
            );
        });
    }
    let all_ready = net.run_until(20, |net| {
        peers
            .iter()
            .all(|peer| net.app(&peer.id).and_then(testing::ready_peer).is_some())
    });
    if !all_ready {
        return None;
    }
    for (left_index, left) in peers.iter().enumerate() {
        for right in peers.iter().skip(left_index.saturating_add(1)) {
            let _ = net
                .app(&left.id)?
                .world()
                .resource::<p2p::Libp2pCommandSender>()
                .send(p2p::Libp2pCommand::AddKadPeer(right.clone()));
            let _ = net
                .app(&left.id)?
                .world()
                .resource::<p2p::Libp2pCommandSender>()
                .send(p2p::Libp2pCommand::Dial(right.clone()));
            let _ = net
                .app(&right.id)?
                .world()
                .resource::<p2p::Libp2pCommandSender>()
                .send(p2p::Libp2pCommand::AddKadPeer(left.clone()));
        }
    }
    let all_connected = net.run_until(60, |net| {
        peers.iter().enumerate().all(|(left_index, left)| {
            peers
                .iter()
                .skip(left_index.saturating_add(1))
                .all(|right| net.router.router.is_connected(&left.id, &right.id))
        })
    });
    if !all_connected {
        return None;
    }
    let prefix = p2p::HistoryKeyPrefix::new(&game, &zone, net.clock);
    for peer in &peers {
        let app = net.app_mut(&peer.id)?;
        testing::join_player(app, &zone, &prefix);
    }
    let topic = identity::Topic::from_replica_sync(&game, &zone);
    let is_synced = net.run_until(80, |net| {
        let all_phase_ready = peers.iter().all(|peer| {
            net.app(&peer.id).is_some_and(|app| {
                app.world()
                    .get_resource::<replica_sync::bevy_systems::SyncState<
                        replica_sync::LogEntry<u32>,
                    >>()
                    .is_some_and(|state| {
                        state.phase == replica_sync::state_machine::Phase::Ready
                    })
            })
        });
        let all_subscribed = peers.iter().all(|peer| {
            net.router
                .router
                .subscribed_topics
                .get(&peer.id)
                .is_some_and(|topics| topics.contains(&topic))
        });
        all_phase_ready && all_subscribed
    });
    if !is_synced {
        return None;
    }
    Some((net, peers, zone))
}

// no test_usage necessary
