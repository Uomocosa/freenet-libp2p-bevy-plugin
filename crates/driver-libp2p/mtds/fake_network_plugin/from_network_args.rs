use std::sync::atomic::{AtomicU32, Ordering};

use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::testing as core_testing;

pub fn from_network_args<Payload>(
    args: &core_testing::NetworkArgs,
) -> testing::FakeNetworkPlugin<Payload> {
    static PEER_COUNTER: AtomicU32 = AtomicU32::new(0);
    let index = PEER_COUNTER.fetch_add(1, Ordering::Relaxed);
    let process = std::process::id();
    let peer = identity::Peer {
        id: identity::PeerId::from(format!("fake-peer-{process}-{index}")),
        addrs: vec![identity::PeerAddr::from("/ip4/127.0.0.1/tcp/4001")],
    };
    let &core_testing::NetworkArgs(network) = args;
    testing::FakeNetworkPlugin {
        network,
        peer,
        marker: std::marker::PhantomData,
    }
}

#[cfg(test)]
mod tests {
    use super::from_network_args;

    use freenet_libp2p_bevy_core::testing as core_testing;

    #[test]
    fn test_usage() {
        let args = core_testing::NetworkArgs(core_testing::Network::Mainnet);
        let plugin = from_network_args::<u8>(&args);
        assert!(matches!(plugin.network, core_testing::Network::Mainnet));
    }
}
