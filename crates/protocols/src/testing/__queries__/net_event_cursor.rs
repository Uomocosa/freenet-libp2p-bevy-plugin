use bevy::ecs::message::MessageCursor;
use bevy::prelude::{App, Messages};

use vocabulary;

#[must_use]
pub fn net_event_cursor(app: &App) -> MessageCursor<vocabulary::NetEvent> {
    app.world()
        .resource::<Messages<vocabulary::NetEvent>>()
        .get_cursor()
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Messages;

    use crate::testing;

    use super::net_event_cursor;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new();
        app.add_message::<vocabulary::NetEvent>();
        let mut cursor = net_event_cursor(&app);
        let messages = app.world().resource::<Messages<vocabulary::NetEvent>>();
        assert!(cursor.read(messages).next().is_none());
    }
}
