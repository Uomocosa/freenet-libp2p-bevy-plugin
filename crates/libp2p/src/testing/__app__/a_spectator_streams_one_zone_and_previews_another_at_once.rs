use crate::plugin;
use crate::testing;
use leyline_protocols::replica_sync;
use leyline_protocols::spectator;
use leyline_protocols::testing as protocols_testing;

const MAX_ROUNDS: usize = 800;
const PUSH_EVERY: usize = 25;

pub fn a_spectator_streams_one_zone_and_previews_another_at_once(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let (mut swarms, stream_zone, stream_prefix, preview_zone, preview_prefix) =
        testing::stream_and_preview(mode)?;
    testing::wait_for_player_history(
        &mut swarms,
        &[(0, &stream_prefix), (2, &preview_prefix)],
        MAX_ROUNDS,
    )?;
    for (slot, zone, prefix) in [
        (spectator::SpectateSlot::Stream, stream_zone, stream_prefix),
        (
            spectator::SpectateSlot::Preview,
            preview_zone,
            preview_prefix,
        ),
    ] {
        protocols_testing::spectate(swarms.app_mut(1)?, slot, zone, prefix);
    }
    for slot in [
        spectator::SpectateSlot::Stream,
        spectator::SpectateSlot::Preview,
    ] {
        swarms.run_until(
            "a slot never bootstrapped from its own zone history",
            MAX_ROUNDS,
            |swarms| {
                swarms
                    .app_mut(1)
                    .is_ok_and(|app| protocols_testing::is_live_with(app, slot, 1, 10))
            },
        )?;
        let mut round: usize = 0;
        swarms.run_until(
            "a slot never saw a live op in its own zone",
            MAX_ROUNDS,
            |swarms| {
                let current_round = round;
                round = round.saturating_add(1);
                if current_round.is_multiple_of(PUSH_EVERY) {
                    for player_index in [0, 2] {
                        if let Ok(player) = swarms.app_mut(player_index) {
                            player
                            .world_mut()
                            .resource_mut::<replica_sync::PendingOps<protocols_testing::KeyValueMap>>()
                            .ops
                            .push(protocols_testing::KeyValueOp { key: 2, value: 20 });
                        }
                    }
                }
                swarms
                    .app_mut(1)
                    .is_ok_and(|app| protocols_testing::is_live_with(app, slot, 2, 20))
            },
        )?;
    }
    swarms.run_until(
        "both zones never counted the spectator",
        MAX_ROUNDS,
        |swarms| {
            swarms
                .app(0)
                .is_ok_and(|player| protocols_testing::spectator_count(player) == 1)
                && swarms
                    .app(2)
                    .is_ok_and(|player| protocols_testing::spectator_count(player) == 1)
        },
    )?;
    protocols_testing::stop_spectating(swarms.app_mut(1)?, spectator::SpectateSlot::Preview);
    swarms.run_until(
        "stopping the preview never dropped its zone count",
        MAX_ROUNDS,
        |swarms| {
            swarms
                .app(0)
                .is_ok_and(|player| protocols_testing::spectator_count(player) == 1)
                && swarms
                    .app(2)
                    .is_ok_and(|player| protocols_testing::spectator_count(player) == 0)
        },
    )?;
    if protocols_testing::has_spectated(swarms.app_mut(1)?, spectator::SpectateSlot::Preview) {
        return Err("stopping the preview never removed its Spectated entity".to_owned());
    }
    if !protocols_testing::has_spectated(swarms.app_mut(1)?, spectator::SpectateSlot::Stream) {
        return Err("stopping the preview removed the stream Spectated entity".to_owned());
    }
    Ok(())
}

// no test_usage necessary
