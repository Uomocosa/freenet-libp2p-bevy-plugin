use crate::identity;
use crate::p2p;
use crate::replica_sync;
use crate::testing;

#[must_use]
pub fn sim_log_players<A>(n: usize) -> Option<testing::SimLogPlayers>
where
    A: p2p::traits::Message,
{
    let game = identity::GameId::from("game-log");
    let zone = identity::ZoneName::from("zone-log");
    let mut keypairs = Vec::new();
    let mut peers = Vec::new();
    for _ in 0..n {
        let keypair = libp2p::identity::Keypair::generate_ed25519();
        let peer = identity::Peer {
            id: identity::PeerId::from(keypair.public().to_peer_id().to_string()),
            addrs: Vec::new(),
        };
        peers.push(peer);
        keypairs.push(keypair);
    }
    let mut net = testing::sim::Net::<u8>::new(game.clone());
    for peer in &peers {
        net.add_peer_with(peer.clone(), testing::TestApp::new().into(), |app| {
            app.add_plugins(
                replica_sync::SyncPlugin::<replica_sync::OpLog<A>>::new(game.clone())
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
            {
                let app = net.app_mut(&left.id)?;
                let mut link = app.world_mut().resource_mut::<p2p::Link<u8>>();
                link.send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(
                    right.clone(),
                )));
                link.send(p2p::Command::Net(p2p::NetCommand::Dial(right.clone())));
            }
            net.app_mut(&right.id)?
                .world_mut()
                .resource_mut::<p2p::Link<u8>>()
                .send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(
                    left.clone(),
                )));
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
                        replica_sync::LogEntry<A>,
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
    Some(testing::SimLogPlayers {
        net,
        peers,
        keypairs,
        zone,
    })
}

// no test_usage necessary
