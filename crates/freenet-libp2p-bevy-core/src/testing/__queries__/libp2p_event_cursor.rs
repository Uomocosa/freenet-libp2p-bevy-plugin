use bevy::ecs::message::MessageCursor;
use bevy::prelude::{App, Messages};

use crate::p2p;

#[must_use]
pub fn libp2p_event_cursor(app: &App) -> MessageCursor<p2p::Libp2pEvent> {
    app.world()
        .resource::<Messages<p2p::Libp2pEvent>>()
        .get_cursor()
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Messages;

    use crate::p2p;
    use crate::testing;

    use super::libp2p_event_cursor;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new();
        app.add_message::<p2p::Libp2pEvent>();
        let mut cursor = libp2p_event_cursor(&app);
        let messages = app.world().resource::<Messages<p2p::Libp2pEvent>>();
        assert!(cursor.read(messages).next().is_none());
    }
}
