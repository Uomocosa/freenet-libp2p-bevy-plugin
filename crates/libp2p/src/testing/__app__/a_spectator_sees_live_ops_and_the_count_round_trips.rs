use crate::plugin;
use crate::testing;
use leyline_protocols::replica_sync;
use leyline_protocols::spectator;
use leyline_protocols::testing as protocols_testing;

const MAX_ROUNDS: usize = 800;
const PUSH_EVERY: usize = 25;

pub fn a_spectator_sees_live_ops_and_the_count_round_trips(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let (mut swarms, zone, prefix) =
        testing::spectator_pair::<protocols_testing::DummyMessage>(mode)?;
    testing::wait_for_player_history(&mut swarms, &[(0, &prefix)], MAX_ROUNDS)?;
    protocols_testing::spectate(
        swarms.app_mut(1)?,
        spectator::SpectateSlot::Preview,
        zone,
        prefix,
    );
    swarms.run_until("bootstrap", MAX_ROUNDS, |swarms| {
        swarms.app_mut(1).is_ok_and(|spectator_app| {
            protocols_testing::is_live_with(spectator_app, spectator::SpectateSlot::Preview, 1, 10)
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
                .resource_mut::<replica_sync::PendingOps<protocols_testing::KeyValueMap>>()
                .ops
                .push(protocols_testing::KeyValueOp { key: 2, value: 20 });
        }
        swarms.app_mut(1).is_ok_and(|spectator_app| {
            protocols_testing::is_live_with(spectator_app, spectator::SpectateSlot::Preview, 2, 20)
        })
    })?;
    swarms.run_until("spectator count", MAX_ROUNDS, |swarms| {
        swarms
            .app(0)
            .is_ok_and(|player| protocols_testing::spectator_count(player) == 1)
    })?;
    protocols_testing::stop_spectating(swarms.app_mut(1)?, spectator::SpectateSlot::Preview);
    swarms.run_until("count dropped", MAX_ROUNDS, |swarms| {
        swarms
            .app(0)
            .is_ok_and(|player| protocols_testing::spectator_count(player) == 0)
    })?;
    if protocols_testing::has_spectated(swarms.app_mut(1)?, spectator::SpectateSlot::Preview) {
        return Err("Stop must remove Spectated".to_owned());
    }
    Ok(())
}

// no test_usage necessary
