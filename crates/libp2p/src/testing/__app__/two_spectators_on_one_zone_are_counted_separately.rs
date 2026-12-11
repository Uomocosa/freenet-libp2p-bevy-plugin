use crate::plugin;
use crate::testing;
use leyline_protocols::spectator;
use leyline_protocols::testing as protocols_testing;

const MAX_ROUNDS: usize = 800;

pub fn two_spectators_on_one_zone_are_counted_separately(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let (mut swarms, zone, prefix) = testing::spectator_trio(mode)?;
    for spectator_index in [1, 2] {
        protocols_testing::spectate(
            swarms.app_mut(spectator_index)?,
            spectator::SpectateSlot::Preview,
            zone.clone(),
            prefix.clone(),
        );
    }
    swarms.run_until(
        "the player never counted both spectators",
        MAX_ROUNDS,
        |swarms| {
            swarms
                .app(0)
                .is_ok_and(|player| protocols_testing::spectator_count(player) == 2)
        },
    )?;
    protocols_testing::stop_spectating(swarms.app_mut(1)?, spectator::SpectateSlot::Preview);
    swarms.run_until(
        "the player never dropped the stopped spectator",
        MAX_ROUNDS,
        |swarms| {
            swarms
                .app(0)
                .is_ok_and(|player| protocols_testing::spectator_count(player) == 1)
        },
    )?;
    Ok(())
}

// no test_usage necessary
