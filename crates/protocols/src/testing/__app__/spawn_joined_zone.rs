use bevy::prelude::{App, Entity};

use crate::peers;
use vocabulary;

#[must_use]
pub fn spawn_joined_zone(
    app: &mut App,
    zone: &vocabulary::ZoneName,
    members: Vec<vocabulary::PeerId>,
    prefix: vocabulary::HistoryKeyPrefix,
    liveness: vocabulary::ZoneLiveness,
) -> Entity {
    let zone_entity = app.world_mut().spawn((zone.clone(), prefix, liveness)).id();
    app.world_mut().spawn((
        peers::Peer::from(vocabulary::PeerId::from("me")),
        peers::Me,
        peers::InZone(zone_entity),
    ));
    for member in members {
        app.world_mut().spawn((
            peers::Peer::from(member),
            peers::InZone(zone_entity),
            peers::Connected,
        ));
    }
    zone_entity
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use vocabulary;

    use super::spawn_joined_zone;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new();
        let zone_entity = spawn_joined_zone(
            &mut app,
            &vocabulary::ZoneName::from("zone"),
            vec![vocabulary::PeerId::from("member")],
            vocabulary::HistoryKeyPrefix::from("prefix"),
            vocabulary::ZoneLiveness {
                is_zone_still_listed: true,
                has_other_history_holders: false,
            },
        );
        assert!(
            app.world()
                .get::<vocabulary::ZoneName>(zone_entity)
                .is_some()
        );
    }
}
