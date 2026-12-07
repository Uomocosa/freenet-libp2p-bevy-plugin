use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::prelude::Messages;

use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::spectator;
use freenet_libp2p_bevy_core::testing as core_testing;

const SETTLE: Duration = Duration::from_millis(25);
const MAX_ROUNDS: usize = 800;
const PUSH_EVERY: usize = 25;

pub fn a_spectator_sees_live_ops_and_the_count_round_trips(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let Some((mut player, mut spectator, zone, prefix)) = testing::spectator_pair(mode) else {
        return Err("the two peers never prepared".to_owned());
    };
    let mut player_events: MessageCursor<p2p::NetEvent> = player
        .world()
        .resource::<Messages<p2p::NetEvent>>()
        .get_cursor();
    let mut history_seen = false;
    let history_ok = testing::update_until(
        MAX_ROUNDS,
        SETTLE,
        &mut player,
        &mut spectator,
        |_, player, _| {
            let messages = player.world().resource::<Messages<p2p::NetEvent>>();
            for event in player_events.read(messages) {
                if let p2p::NetEvent::HistoryRecordStored {
                    id: p2p::ZoneHistoryRecordKind::Manifest(stored),
                } = event
                    && stored == &prefix
                {
                    history_seen = true;
                }
            }
            history_seen
        },
    );
    if !history_ok {
        return Err("the player never wrote its history".to_owned());
    }
    core_testing::spectate(
        &mut spectator,
        spectator::SpectateSlot::Preview,
        zone,
        prefix,
    );
    let bootstrapped = testing::update_until(
        MAX_ROUNDS,
        SETTLE,
        &mut player,
        &mut spectator,
        |_, _, spectator| {
            core_testing::is_live_with(spectator, spectator::SpectateSlot::Preview, 1, 10)
        },
    );
    if !bootstrapped {
        return Err("the spectator never bootstrapped from the zone history".to_owned());
    }
    let live_ok = testing::update_until(
        MAX_ROUNDS,
        SETTLE,
        &mut player,
        &mut spectator,
        |round, player, spectator| {
            if round % PUSH_EVERY == 0 {
                player
                    .world_mut()
                    .resource_mut::<replica_sync::PendingOps<core_testing::KeyValueMap>>()
                    .ops
                    .push(core_testing::KeyValueOp { key: 2, value: 20 });
            }
            core_testing::is_live_with(spectator, spectator::SpectateSlot::Preview, 2, 20)
        },
    );
    if !live_ok {
        return Err("the spectator never saw a live op".to_owned());
    }
    let counted = testing::update_until(
        MAX_ROUNDS,
        SETTLE,
        &mut player,
        &mut spectator,
        |_, player, _| core_testing::spectator_count(player) == 1,
    );
    if !counted {
        return Err("the player never counted the spectator".to_owned());
    }
    core_testing::stop_spectating(&mut spectator, spectator::SpectateSlot::Preview);
    let dropped = testing::update_until(
        MAX_ROUNDS,
        SETTLE,
        &mut player,
        &mut spectator,
        |_, player, _| core_testing::spectator_count(player) == 0,
    );
    if !dropped {
        return Err("the player never dropped the stopped spectator".to_owned());
    }
    if core_testing::has_spectated(&mut spectator, spectator::SpectateSlot::Preview) {
        return Err("Stop must remove Spectated".to_owned());
    }
    Ok(())
}

// no test_usage necessary
