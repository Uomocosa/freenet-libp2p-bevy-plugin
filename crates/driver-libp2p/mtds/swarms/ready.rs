use std::time::Duration;

use crate::testing;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::testing as core_testing;

const READY_ROUNDS: usize = 600;
const SETTLE: Duration = Duration::from_millis(5);

pub fn ready<Payload: p2p::traits::Message>(
    swarms: &mut testing::Swarms<Payload>,
) -> Result<&mut testing::Swarms<Payload>, String> {
    for round in 0..READY_ROUNDS {
        swarms.update_all();
        let testing::Swarms { apps, peers, .. } = &mut *swarms;
        for (peer_index, peer) in peers.iter_mut().enumerate() {
            if peer.is_none() {
                let Some(app) = apps.get(peer_index) else {
                    continue;
                };
                *peer = core_testing::ready_peer(app).map(|ready| core_testing::dialable(&ready));
                tracing::debug!(
                    target: "testing",
                    stage = "ready",
                    round,
                    peer_index,
                    peer = ?peer,
                    "checked peer readiness"
                );
            }
        }
        if peers.iter().all(Option::is_some) {
            tracing::debug!(
                target: "testing",
                stage = "ready",
                round,
                peer_count = peers.len(),
                "every peer is ready"
            );
            return Ok(swarms);
        }
        std::thread::sleep(SETTLE);
    }
    Err(format!("ready timed out after {READY_ROUNDS} rounds"))
}

// no test_usage necessary
