use std::time::{Duration, Instant};

use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::replica_sync::traits::ReplicatedState as _;
use freenet_libp2p_bevy_core::testing as core_testing;

const PEER_COUNT: usize = 8;
const SYNC_ROUNDS: usize = 800;
const CONVERGE_ROUNDS: usize = 1600;

#[rustfmt::skip]
#[must_use = "returns the scenario result"]
pub fn eight_peers_author_two_actions_each_and_converge(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let game = identity::GameId::from("game-log");
    let zone = identity::ZoneName::from("zone-log");
    let mut swarms = testing::Swarms::<core_testing::DummyMessage>::new(&game, PEER_COUNT, mode, |_, app| {
        app.add_plugins(
            replica_sync::SyncPlugin::<replica_sync::OpLog<u32>>::new(game.clone())
                .with_anti_entropy_config(Some(replica_sync::AntiEntropyConfig {
                    interval: Duration::from_millis(100),
                    ..replica_sync::AntiEntropyConfig::default()
                }))
                .with_history_config(None),
        );
    });
    swarms.ready()?.full_mesh()?;
    swarms.join_all(&zone);
    swarms.run_until("peers sync", SYNC_ROUNDS, |swarms| {
        (0..PEER_COUNT).all(|index| {
            swarms.app(index).is_ok_and(|app| {
                app.world()
                    .get_resource::<replica_sync::bevy_systems::SyncState<replica_sync::LogEntry<u32>>>()
                    .is_some_and(|state| state.phase == replica_sync::state_machine::Phase::Ready)
            })
        })
    })?;
    let started = Instant::now();
    for round in 0..2_u32 {
        for peer_index in 0..PEER_COUNT {
            let action = round.saturating_mul(100).saturating_add(u32::try_from(peer_index).unwrap_or_default());
            let peer_id = swarms.peer(peer_index)?.id.clone();
            let app = swarms.app_mut(peer_index)?;
            let entry = app.world_mut().resource_mut::<replica_sync::OpLog<u32>>().author(&peer_id, action);
            app.world_mut().resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<u32>>>().send(entry);
        }
        swarms.update_all();
    }
    swarms.run_until("converge", CONVERGE_ROUNDS, |swarms| {
        let snapshots = (0..PEER_COUNT)
            .map(|index| swarms.app(index).ok().map(|app| app.world().resource::<replica_sync::OpLog<u32>>().snapshot()))
            .collect::<Option<Vec<_>>>();
        let Some(snapshots) = snapshots else { return false; };
        let Some(first) = snapshots.first() else { return false; };
        snapshots.len() == PEER_COUNT && first.len() == 16 && snapshots.iter().all(|log| log == first)
    })?;
    let elapsed = started.elapsed();
    eprintln!("8 peers x 2 actions convergence wall time: {elapsed:?}");
    if elapsed.as_secs() >= 120 {
        return Err(format!("convergence exceeded 120s: {elapsed:?}"));
    }
    Ok(())
}

// no test_usage necessary
