use tracing::debug;

use crate::testing;

pub async fn pause(fake: &testing::harness::FakeFreenet) {
    fake.state.lock().await.paused = true;
    debug!(target: "testing", "fake-freenet: paused");
}

// no test_usage necessary
