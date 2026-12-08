use crate::testing;
use freenet_libp2p_bevy_core::p2p;

pub fn update_all<Payload: p2p::traits::Message>(swarms: &mut testing::Swarms<Payload>) {
    for app in &mut swarms.apps {
        app.update();
    }
    tracing::debug!(
        target: "testing",
        stage = "update_all",
        peer_count = swarms.apps.len(),
        "updated every app"
    );
}

// no test_usage necessary
