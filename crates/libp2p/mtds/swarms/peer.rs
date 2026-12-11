use crate::testing;
use leyline_protocols::p2p;
use vocabulary;

pub fn peer<Payload: p2p::traits::Message>(
    swarms: &testing::Swarms<Payload>,
    index: usize,
) -> Result<&vocabulary::Peer, String> {
    swarms
        .peers
        .get(index)
        .and_then(Option::as_ref)
        .ok_or_else(|| format!("peer {index} is not ready"))
}

// no test_usage necessary
