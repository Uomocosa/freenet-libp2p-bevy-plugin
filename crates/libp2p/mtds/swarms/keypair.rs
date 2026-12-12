use crate::testing;

pub fn keypair<Payload: vocabulary::GamePayload>(
    swarms: &testing::Swarms<Payload>,
    index: usize,
) -> Result<&libp2p::identity::Keypair, String> {
    swarms
        .keypairs
        .get(index)
        .ok_or_else(|| format!("keypair index {index} is out of range"))
}

// no test_usage necessary
