use crate::testing;
use freenet_libp2p_bevy_core::p2p;

pub fn keypair<Payload: p2p::traits::Message>(
    swarms: &testing::Swarms<Payload>,
    index: usize,
) -> Result<&libp2p::identity::Keypair, String> {
    swarms
        .keypairs
        .get(index)
        .ok_or_else(|| format!("keypair index {index} is out of range"))
}

// no test_usage necessary
