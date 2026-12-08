use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

pub fn peer<Payload: p2p::traits::Message>(
    swarms: &testing::Swarms<Payload>,
    index: usize,
) -> Result<&identity::Peer, String> {
    swarms
        .peers
        .get(index)
        .and_then(Option::as_ref)
        .ok_or_else(|| format!("peer {index} is not ready"))
}

// no test_usage necessary
