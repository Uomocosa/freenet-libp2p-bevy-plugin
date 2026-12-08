use bevy::prelude::App;

use crate::testing;
use freenet_libp2p_bevy_core::p2p;

pub fn app<Payload: p2p::traits::Message>(
    swarms: &testing::Swarms<Payload>,
    index: usize,
) -> Result<&App, String> {
    swarms
        .apps
        .get(index)
        .map(|app| &**app)
        .ok_or_else(|| format!("peer index {index} is out of range"))
}

// no test_usage necessary
