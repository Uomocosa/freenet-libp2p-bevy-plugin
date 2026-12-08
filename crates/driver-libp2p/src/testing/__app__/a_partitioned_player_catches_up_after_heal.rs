use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::testing as core_testing;

const SYNC_ROUNDS: usize = 400;
const PARTITION_ROUNDS: usize = 100;
const RECOVER_ROUNDS: usize = 2000;

#[rustfmt::skip]
#[must_use = "returns the scenario result"]
pub fn a_partitioned_player_catches_up_after_heal(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let game = identity::GameId::from("game-sync");
    let zone = identity::ZoneName::from("zone-sync");
    let mut swarms = testing::Swarms::<core_testing::DummyMessage>::new(&game, 2, mode, |_, app| {
        app.add_plugins(
            replica_sync::SyncPlugin::<core_testing::KeyValueMap>::new(game.clone())
                .with_anti_entropy_config(Some(replica_sync::AntiEntropyConfig {
                    interval: std::time::Duration::from_millis(100),
                    ..replica_sync::AntiEntropyConfig::default()
                }))
                .with_history_config(None),
        );
    });
    let has_op = |swarms: &testing::Swarms, index: usize, key: u8, value: u32| {
        swarms.app(index).is_ok_and(|app| {
            app.world()
                .get_resource::<core_testing::KeyValueMap>()
                .is_some_and(|map| map.entries.get(&key) == Some(&value))
        })
    };
    swarms.ready()?.dial(0, 1)?;
    swarms.join_all(&zone);
    swarms.run_until("players sync", SYNC_ROUNDS, |swarms| {
        (0..2).all(|index| {
            swarms.app(index).is_ok_and(|app| {
                app.world()
                    .get_resource::<replica_sync::bevy_systems::SyncState<core_testing::KeyValueOp>>()
                    .is_some_and(|state| state.phase == replica_sync::state_machine::Phase::Ready)
            })
        })
    })?;
    swarms
        .app_mut(0)?
        .world_mut()
        .resource_mut::<replica_sync::PendingOps<core_testing::KeyValueMap>>()
        .ops
        .push(core_testing::KeyValueOp { key: 1, value: 10 });
    swarms.run_until("initial op", SYNC_ROUNDS, |swarms| {
        has_op(swarms, 0, 1, 10) && has_op(swarms, 1, 1, 10)
    })?;
    swarms.block(0, 1)?;
    swarms
        .app_mut(0)?
        .world_mut()
        .resource_mut::<replica_sync::PendingOps<core_testing::KeyValueMap>>()
        .ops
        .push(core_testing::KeyValueOp { key: 2, value: 20 });
    if swarms
        .run_until("partition", PARTITION_ROUNDS, |swarms| has_op(swarms, 1, 2, 20))
        .is_ok()
    {
        return Err("B received key 2 while partitioned".to_owned());
    }
    swarms.heal(0, 1)?;
    swarms.run_until("recover", RECOVER_ROUNDS, |swarms| has_op(swarms, 1, 2, 20))?;
    let a_map = swarms
        .app(0)?
        .world()
        .get_resource::<core_testing::KeyValueMap>()
        .cloned()
        .ok_or("missing a map")?;
    let b_map = swarms
        .app(1)?
        .world()
        .get_resource::<core_testing::KeyValueMap>()
        .cloned()
        .ok_or("missing b map")?;
    if a_map != b_map {
        return Err("maps diverged after heal".to_owned());
    }
    Ok(())
}

// no test_usage necessary
