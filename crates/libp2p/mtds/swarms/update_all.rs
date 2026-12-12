use crate::testing;
use vocabulary;

pub fn update_all<Payload: vocabulary::GamePayload>(swarms: &mut testing::Swarms<Payload>) {
    for app in &mut swarms.apps {
        app.update();
    }
    tracing::debug!(
        stage = "update_all",
        peer_count = swarms.apps.len(),
        "updated every app"
    );
}

// no test_usage necessary
