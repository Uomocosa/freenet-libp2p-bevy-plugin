use tracing::debug;

use crate::testing;

pub async fn register_peer(
    fake: &testing::harness::FakeFreenet,
    name: impl Into<String>,
    port: u16,
) {
    let mut state = fake.state.lock().await;
    let name = name.into();
    debug!(target: "testing", peer = %name, port, "fake-freenet: register peer");
    state.peers.push((name, port));
    drop(state);
}

// no test_usage necessary
