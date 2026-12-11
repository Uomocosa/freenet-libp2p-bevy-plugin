use std::sync::atomic::{AtomicU32, Ordering};

use crate::testing;
use leyline_protocols::testing as protocols_testing;
use vocabulary;

pub fn from_network_args<Payload>(
    args: &protocols_testing::NetworkArgs,
) -> testing::FakeNetworkPlugin<Payload> {
    static PEER_COUNTER: AtomicU32 = AtomicU32::new(0);
    let index = PEER_COUNTER.fetch_add(1, Ordering::Relaxed);
    let process = std::process::id();
    let peer = vocabulary::Peer {
        id: vocabulary::PeerId::from(format!("fake-peer-{process}-{index}")),
        addrs: vec![vocabulary::PeerAddr::from("/ip4/127.0.0.1/tcp/4001")],
    };
    let &protocols_testing::NetworkArgs(network) = args;
    testing::FakeNetworkPlugin {
        network,
        peer,
        marker: std::marker::PhantomData,
    }
}

#[cfg(test)]
mod tests {
    use super::from_network_args;

    use leyline_protocols::testing as protocols_testing;

    #[test]
    fn test_usage() {
        let args = protocols_testing::NetworkArgs(protocols_testing::Network::Mainnet);
        let plugin = from_network_args::<u8>(&args);
        assert!(matches!(
            plugin.network,
            protocols_testing::Network::Mainnet
        ));
    }
}
