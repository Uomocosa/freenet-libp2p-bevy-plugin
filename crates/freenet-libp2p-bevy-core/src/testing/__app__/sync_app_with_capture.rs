use bevy::prelude::Update;

use crate::replica_sync;
use crate::testing;
use vocabulary;

#[must_use]
pub fn sync_app_with_capture(game: vocabulary::GameId) -> testing::TestApp {
    let mut app = testing::TestApp::new();
    app.insert_resource(replica_sync::SyncGame(game));
    app.init_resource::<replica_sync::bevy_systems::SyncState<u8>>();
    app.init_resource::<testing::CapturedOutputs<u8>>();
    app.add_systems(Update, testing::bevy_systems::capture_zone_inputs::<u8>);
    app
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use vocabulary;

    use super::sync_app_with_capture;

    #[test]
    fn test_usage() {
        let app = sync_app_with_capture(vocabulary::GameId::from("game"));
        assert!(
            app.world()
                .contains_resource::<testing::CapturedOutputs<u8>>()
        );
    }
}
