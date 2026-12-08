use bevy::ecs::message::MessageCursor;
use bevy::prelude::Messages;

use crate::testing;
use freenet_libp2p_bevy_core::p2p;

pub fn wait_for_player_history<Payload: p2p::traits::Message>(
    swarms: &mut testing::Swarms<Payload>,
    player_index: usize,
    prefix: &p2p::HistoryKeyPrefix,
    rounds: usize,
) -> Result<(), String> {
    let mut events: MessageCursor<p2p::NetEvent> = swarms
        .app(player_index)?
        .world()
        .resource::<Messages<p2p::NetEvent>>()
        .get_cursor();
    let mut seen = false;
    swarms.run_until("the player never wrote its history", rounds, |swarms| {
        let Some(player) = swarms.app(player_index).ok() else {
            return false;
        };
        let messages = player.world().resource::<Messages<p2p::NetEvent>>();
        for event in events.read(messages) {
            if let p2p::NetEvent::HistoryRecordStored {
                id: p2p::ZoneHistoryRecordKind::Manifest(stored),
            } = event
                && stored == prefix
            {
                seen = true;
            }
        }
        seen
    })
}

// no test_usage necessary
