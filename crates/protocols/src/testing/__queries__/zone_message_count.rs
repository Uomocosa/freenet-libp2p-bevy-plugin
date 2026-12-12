use bevy::prelude::App;

use crate::p2p;
use vocabulary;

#[must_use]
pub fn zone_message_count<P: vocabulary::GamePayload>(
    app: &App,
    zone: &vocabulary::ZoneName,
) -> usize {
    app.world()
        .get_resource::<p2p::PendingEvents<P>>()
        .map_or(0, |events| {
            events
                .iter()
                .filter(
                    |event| matches!(event, vocabulary::Incoming::ZoneMessage { zone: seen, .. } if seen == zone),
                )
                .count()
        })
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;
    use vocabulary;

    use super::zone_message_count;

    #[test]
    fn test_usage() {
        let zone = vocabulary::ZoneName::from("zone");
        let mut app = testing::TestApp::new();
        app.insert_resource(p2p::PendingEvents::<u8>(vec![
            vocabulary::Incoming::ZoneMessage {
                zone: zone.clone(),
                from: vocabulary::PeerId::from("a"),
                payload: 7,
            },
            vocabulary::Incoming::ZoneMessage {
                zone: vocabulary::ZoneName::from("other"),
                from: vocabulary::PeerId::from("a"),
                payload: 7,
            },
        ]));
        assert_eq!(zone_message_count::<u8>(&app, &zone), 1);
    }
}
