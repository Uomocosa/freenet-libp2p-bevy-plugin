use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::prelude::{App, Messages};

use crate::identity;
use crate::p2p;
use crate::testing;

#[must_use]
pub fn wait_connected(
    app: &mut App,
    events: &mut MessageCursor<p2p::Libp2pEvent>,
    peer: &identity::PeerId,
    rounds: usize,
    settle: Duration,
) -> bool {
    testing::wait_until(rounds, settle, |_| {
        app.update();
        let messages = app.world().resource::<Messages<p2p::Libp2pEvent>>();
        for event in events.read(messages) {
            if let p2p::Libp2pEvent::PeerConnected(id) = event
                && id == peer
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

    use crate::identity;
    use crate::p2p;
    use crate::testing;

    use super::wait_connected;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new();
        app.add_message::<p2p::Libp2pEvent>();
        let mut events = testing::libp2p_event_cursor(&app);
        let peer = identity::PeerId::from("a");
        app.world_mut()
            .resource_mut::<Messages<p2p::Libp2pEvent>>()
            .write(p2p::Libp2pEvent::PeerConnected(peer.clone()));
        assert!(wait_connected(
            &mut app,
            &mut events,
            &peer,
            1,
            Duration::ZERO
        ));
        assert!(!wait_connected(
            &mut app,
            &mut events,
            &identity::PeerId::from("other"),
            1,
            Duration::ZERO
        ));
    }
}
