use std::time::Duration;

use crate::plugin;
use crate::testing;
use leyline_protocols::p2p;
use leyline_protocols::replica_sync;
use leyline_protocols::testing as protocols_testing;
use vocabulary;

const SYNC_ROUNDS: usize = 800;

pub fn log_players<A: p2p::traits::Message>(
    count: usize,
    mode: plugin::TransportMode,
) -> Result<testing::Swarms, String> {
    let game = vocabulary::GameId::from("game-log");
    let zone = vocabulary::ZoneName::from("zone-log");
    let mut swarms =
        testing::Swarms::<protocols_testing::DummyMessage>::new(&game, count, mode, |_, app| {
            app.add_plugins(
                replica_sync::SyncPlugin::<replica_sync::OpLog<A>>::new(game.clone())
                    .with_anti_entropy_config(Some(replica_sync::AntiEntropyConfig {
                        interval: Duration::from_millis(100),
                        ..replica_sync::AntiEntropyConfig::default()
                    }))
                    .with_history_config(None),
            );
        });
    swarms.ready()?.full_mesh()?;
    swarms.join_all(&zone);
    swarms.run_until("log players sync", SYNC_ROUNDS, |swarms| {
        (0..count).all(|index| {
            swarms.app(index).is_ok_and(|app| {
                app.world()
                    .get_resource::<replica_sync::bevy_systems::SyncState<
                        replica_sync::LogEntry<A>,
                    >>()
                    .is_some_and(|state| {
                        state.phase == replica_sync::state_machine::Phase::Ready
                    })
            })
        })
    })?;
    Ok(swarms)
}

// no test_usage necessary
