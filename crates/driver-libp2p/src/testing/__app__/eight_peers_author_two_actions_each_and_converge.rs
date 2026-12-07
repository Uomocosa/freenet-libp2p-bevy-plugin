use std::time::{Duration, Instant};

use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::replica_sync::traits::ReplicatedState as _;
use freenet_libp2p_bevy_core::testing as core_testing;
use freenet_libp2p_bevy_core::time;

const PEER_COUNT: usize = 8;
const READY_ROUNDS: usize = 600;
const SYNC_ROUNDS: usize = 800;
const CONVERGE_ROUNDS: usize = 1600;
const SETTLE: Duration = Duration::from_millis(5);

#[rustfmt::skip]
#[must_use = "returns the scenario result"]
pub fn eight_peers_author_two_actions_each_and_converge(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let game = identity::GameId::from("game-log");
    let zone = identity::ZoneName::from("zone-log");
    let mut apps: Vec<core_testing::TestApp> = (0..PEER_COUNT).map(|_| {
        let mut app = core_testing::TestApp::new();
        app.add_plugins(plugin::P2PPlugin(
            plugin::Config::<core_testing::DummyMessage>::new(mode, plugin::MdnsMode::Disabled)
                .with_game(game.clone())
                .with_gossipsub(plugin::GossipsubConfig {
                    heartbeat: Duration::from_millis(10),
                    ..plugin::GossipsubConfig::default()
                })
                .with_ready_debounce(Duration::from_millis(10)),
        ));
        app.add_plugins(
            replica_sync::SyncPlugin::<replica_sync::OpLog<u32>>::new(game.clone())
                .with_anti_entropy_config(Some(replica_sync::AntiEntropyConfig {
                    interval: Duration::from_millis(100),
                    ..replica_sync::AntiEntropyConfig::default()
                }))
                .with_history_config(None),
        );
        app.update();
        app
    }).collect();
    let mut peers: Vec<Option<identity::Peer>> = vec![None; PEER_COUNT];
    for _ in 0..READY_ROUNDS {
        for (app, peer) in apps.iter_mut().zip(peers.iter_mut()) { app.update(); if peer.is_none() { *peer = core_testing::ready_peer(app); } }
        if peers.iter().all(Option::is_some) { break; }
        std::thread::sleep(SETTLE);
    }
    let dialable_peers = peers.iter().map(|peer| peer.as_ref().map(core_testing::dialable)).collect::<Option<Vec<_>>>().ok_or("peer not ready")?;
    testing::connect_full_mesh(&mut apps, &dialable_peers)?;
    let prefix = p2p::HistoryKeyPrefix::new(&game, &zone, time::UnixTime::now());
    for app in &mut apps { core_testing::join_player(app, &zone, &prefix); }
    let mut synced = false;
    for _ in 0..SYNC_ROUNDS {
        for app in &mut apps { app.update(); }
        if apps.iter().all(|app| app.world().get_resource::<replica_sync::bevy_systems::SyncState<replica_sync::LogEntry<u32>>>().is_some_and(|state| state.phase == replica_sync::state_machine::Phase::Ready)) { synced = true; break; }
        std::thread::sleep(SETTLE);
    }
    if !synced { return Err("peers did not sync".to_owned()); }
    let started = Instant::now();
    for round in 0..2_u32 {
        for (peer_index, app) in apps.iter_mut().enumerate() {
            let action = round.saturating_mul(100).saturating_add(u32::try_from(peer_index).unwrap_or_default());
            let Some(peer) = peers.get(peer_index).and_then(Option::as_ref) else { return Err("missing peer id".to_owned()); };
            let entry = app.world_mut().resource_mut::<replica_sync::OpLog<u32>>().author(&peer.id, action);
            app.world_mut().resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<u32>>>().send(entry);
        }
        for app in &mut apps { app.update(); }
    }
    let mut converged = false;
    for _ in 0..CONVERGE_ROUNDS {
        for app in &mut apps { app.update(); }
        let mut logs = apps.iter().map(|app| app.world().resource::<replica_sync::OpLog<u32>>().snapshot());
        let Some(first) = logs.next() else { return Err("missing log".to_owned()); };
        if first.len() == 16 && logs.all(|log| log == first) { converged = true; break; }
        std::thread::sleep(SETTLE);
    }
    let elapsed = started.elapsed();
    eprintln!("8 peers x 2 actions convergence wall time: {elapsed:?}");
    if !converged { return Err("8 peers did not converge to identical 16-entry log".to_owned()); }
    if elapsed.as_secs() >= 120 { return Err(format!("convergence exceeded 120s: {elapsed:?}")); }
    Ok(())
}

// no test_usage necessary
