use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::prelude::{App, Messages};

use crate::p2p;
use crate::testing;

#[must_use]
pub fn wait_for_history(
    player: &mut App,
    events: &mut MessageCursor<p2p::Libp2pEvent>,
    prefix: &p2p::HistoryKeyPrefix,
    rounds: usize,
    settle: Duration,
) -> bool {
    testing::wait_until(rounds, settle, |_| {
        player.update();
        let messages = player.world().resource::<Messages<p2p::Libp2pEvent>>();
        for event in events.read(messages) {
            if let p2p::Libp2pEvent::HistoryRecordStored {
                id: p2p::ZoneHistoryRecordKind::Manifest(stored),
            } = event
                && stored == prefix
            {
                return true;
            }
        }
        false
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::prelude::Messages;

    use crate::p2p;
    use crate::testing;

    use super::wait_for_history;

    #[test]
    fn test_usage() {
        let mut player = testing::TestApp::new();
        player.add_message::<p2p::Libp2pEvent>();
        let mut events = testing::libp2p_event_cursor(&player);
        let prefix = p2p::HistoryKeyPrefix::from("prefix");
        player
            .world_mut()
            .resource_mut::<Messages<p2p::Libp2pEvent>>()
            .write(p2p::Libp2pEvent::HistoryRecordStored {
                id: p2p::ZoneHistoryRecordKind::Manifest(prefix.clone()),
            });
        assert!(wait_for_history(
            &mut player,
            &mut events,
            &prefix,
            1,
            Duration::ZERO
        ));
        assert!(!wait_for_history(
            &mut player,
            &mut events,
            &p2p::HistoryKeyPrefix::from("other"),
            1,
            Duration::ZERO
        ));
    }
}
