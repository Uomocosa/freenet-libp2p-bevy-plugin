use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::spectator;
use freenet_libp2p_bevy_core::testing as core_testing;

const MAX_ROUNDS: usize = 800;
const NEGATIVE_ROUNDS: usize = 40;
const PUSH_EVERY: usize = 25;
const NEGATIVE_PUSH_EVERY: usize = 10;

pub fn a_non_member_spectator_receives_zone_messages_until_stop(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let (mut swarms, zone, prefix) = testing::spectator_pair::<u8>(mode)?;
    let topic = identity::Topic::from_zone(&swarms.game, &zone);
    let data =
        bincode::serialize(&42u8).map_err(|error| format!("zone message encode: {error}"))?;
    testing::wait_for_player_history(&mut swarms, &[(0, &prefix)], MAX_ROUNDS)?;
    core_testing::spectate(
        swarms.app_mut(1)?,
        spectator::SpectateSlot::Preview,
        zone.clone(),
        prefix,
    );
    swarms.run_until(
        "the spectator never bootstrapped from the zone history",
        MAX_ROUNDS,
        |swarms| {
            swarms.app_mut(1).is_ok_and(|spectator_app| {
                core_testing::is_live_with(spectator_app, spectator::SpectateSlot::Preview, 1, 10)
            })
        },
    )?;
    let mut round: usize = 0;
    swarms.run_until(
        "the spectator never saw a zone message on the watched topic",
        MAX_ROUNDS,
        |swarms| {
            let current_round = round;
            round = round.saturating_add(1);
            if current_round.is_multiple_of(PUSH_EVERY)
                && let Ok(player) = swarms.app_mut(0)
            {
                core_testing::publish_zone_message(player, &topic, &data);
            }
            swarms.app(1).is_ok_and(|spectator_app| {
                core_testing::zone_message_count::<u8>(spectator_app, &zone) > 0
            })
        },
    )?;
    core_testing::stop_spectating(swarms.app_mut(1)?, spectator::SpectateSlot::Preview);
    swarms.run_until("Stop never removed Spectated", MAX_ROUNDS, |swarms| {
        swarms.app_mut(1).is_ok_and(|spectator_app| {
            !core_testing::has_spectated(spectator_app, spectator::SpectateSlot::Preview)
        })
    })?;
    swarms.run_until(
        "the player never observed the spectator leave after Stop",
        MAX_ROUNDS,
        |swarms| {
            swarms
                .app(0)
                .is_ok_and(|player| core_testing::spectator_count(player) == 0)
        },
    )?;
    swarms
        .app_mut(1)?
        .world_mut()
        .resource_mut::<p2p::PendingEvents<u8>>()
        .take_all();
    let mut round: usize = 0;
    let kept_receiving = swarms.run_until(
        "checking zone messages after Stop",
        NEGATIVE_ROUNDS,
        |swarms| {
            let current_round = round;
            round = round.saturating_add(1);
            if current_round.is_multiple_of(NEGATIVE_PUSH_EVERY)
                && let Ok(player) = swarms.app_mut(0)
            {
                core_testing::publish_zone_message(player, &topic, &data);
            }
            swarms.app(1).is_ok_and(|spectator_app| {
                core_testing::zone_message_count::<u8>(spectator_app, &zone) > 0
            })
        },
    );
    if kept_receiving.is_ok() {
        return Err("the spectator kept receiving zone messages after Stop".to_owned());
    }
    Ok(())
}

// no test_usage necessary
