use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::spectator;
use freenet_libp2p_bevy_core::testing as core_testing;

const MAX_ROUNDS: usize = 800;
const PUSH_EVERY: usize = 25;

pub fn a_spectator_sees_live_ops_and_the_count_round_trips(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let (mut swarms, zone, prefix) = testing::spectator_pair::<core_testing::DummyMessage>(mode)?;
    testing::wait_for_player_history(&mut swarms, &[(0, &prefix)], MAX_ROUNDS)?;
    core_testing::spectate(
        swarms.app_mut(1)?,
        spectator::SpectateSlot::Preview,
        zone,
        prefix,
    );
    swarms.run_until("bootstrap", MAX_ROUNDS, |swarms| {
        swarms.app_mut(1).is_ok_and(|spectator_app| {
            core_testing::is_live_with(spectator_app, spectator::SpectateSlot::Preview, 1, 10)
        })
    })?;
    let mut round: usize = 0;
    swarms.run_until("live op", MAX_ROUNDS, |swarms| {
        let current_round = round;
        round = round.saturating_add(1);
        if current_round.is_multiple_of(PUSH_EVERY)
            && let Ok(player) = swarms.app_mut(0)
        {
            player
                .world_mut()
                .resource_mut::<replica_sync::PendingOps<core_testing::KeyValueMap>>()
                .ops
                .push(core_testing::KeyValueOp { key: 2, value: 20 });
        }
        swarms.app_mut(1).is_ok_and(|spectator_app| {
            core_testing::is_live_with(spectator_app, spectator::SpectateSlot::Preview, 2, 20)
        })
    })?;
    swarms.run_until("spectator count", MAX_ROUNDS, |swarms| {
        swarms
            .app(0)
            .is_ok_and(|player| core_testing::spectator_count(player) == 1)
    })?;
    core_testing::stop_spectating(swarms.app_mut(1)?, spectator::SpectateSlot::Preview);
    swarms.run_until("count dropped", MAX_ROUNDS, |swarms| {
        swarms
            .app(0)
            .is_ok_and(|player| core_testing::spectator_count(player) == 0)
    })?;
    if core_testing::has_spectated(swarms.app_mut(1)?, spectator::SpectateSlot::Preview) {
        return Err("Stop must remove Spectated".to_owned());
    }
    Ok(())
}

// no test_usage necessary
