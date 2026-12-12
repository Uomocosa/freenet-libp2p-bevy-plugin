use crate::testing;
use vocabulary;

pub fn peer<Payload: vocabulary::GamePayload>(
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
