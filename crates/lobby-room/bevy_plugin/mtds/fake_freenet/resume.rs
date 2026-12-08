use tracing::debug;

use crate::testing;

pub async fn resume(fake: &testing::harness::FakeFreenet) {
    fake.state.lock().await.paused = false;
    debug!(target: "testing", "fake-freenet: resumed");
}

// no test_usage necessary
