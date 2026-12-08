use std::time::Duration;

use crate::testing;
use freenet_libp2p_bevy_core::p2p;

const SETTLE: Duration = Duration::from_millis(5);

pub fn run_until<Payload: p2p::traits::Message>(
    swarms: &mut testing::Swarms<Payload>,
    stage: &str,
    rounds: usize,
    mut done: impl FnMut(&mut testing::Swarms<Payload>) -> bool,
) -> Result<(), String> {
    for round in 0..rounds {
        swarms.update_all();
        if done(swarms) {
            tracing::debug!(target: "testing", stage, round, "condition met");
            return Ok(());
        }
        std::thread::sleep(SETTLE);
    }
    Err(format!("{stage} timed out after {rounds} rounds"))
}

// no test_usage necessary
