use tracing::debug;

use crate::testing;

pub fn spawn_pump_task(fake: &testing::harness::FakeFreenet) -> tokio::task::JoinHandle<()> {
    let this = fake.clone();
    let pump_interval = fake.pump_interval;
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(pump_interval);
        loop {
            interval.tick().await;
            if let Err(error) = this.pump().await {
                debug!(target: "testing", %error, "fake-freenet: pump error");
            }
        }
    })
}

// no test_usage necessary
