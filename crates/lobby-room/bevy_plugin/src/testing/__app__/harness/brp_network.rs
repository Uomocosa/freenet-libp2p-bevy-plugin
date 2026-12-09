use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;
use freenet_libp2p_bevy_core::freenet_node;
use freenet_libp2p_bevy_core::testing::harness as core_harness;

use crate::testing;

pub struct BrpNetwork {
    pub(crate) network: testing::Network,
    pub(crate) token: String,
    pub deadlines: core_harness::Deadlines,
    pub(crate) run_dir: PathBuf,
    pub(crate) display: Option<core_harness::E2EDisplay>,
    pub(crate) _helper_nodes: Vec<freenet_node::NodeDir>,
    pub freenet: Option<testing::harness::FakeFreenet>,
    pub(crate) _freenet_pump: Option<testing::harness::FakeFreenetPumpGuard>,
    pub(crate) _peer_port_sink_guard: Option<testing::harness::PeerPortSinkGuard>,
    pub(crate) _test_network: Option<testing::harness::TestNet>,
    pub(crate) testnet_gateway: Option<freenet_node::Gateway>,
}

impl BrpNetwork {
    pub async fn prepare() -> Result<Self, String> {
        Self::prepare_for(testing::Network::from_env()).await
    }
    pub async fn prepare_for(network: testing::Network) -> Result<Self, String> {
        core_harness::init_test_logging()?;
        Self::try_from_network_setup(network, testing::harness::LobbySetup::Ensured).await
    }
}

#[atomic_delegates]
impl BrpNetwork {
    pub async fn try_from_network_setup(
        network: testing::Network,
        setup: testing::harness::LobbySetup,
    ) -> Result<Self, String> {
    }
    pub(crate) async fn try_from_testnet_setup(
        setup: testing::harness::LobbySetup,
        stamp: u64,
        run_dir: PathBuf,
        display: Option<core_harness::E2EDisplay>,
        deadlines: core_harness::Deadlines,
    ) -> Result<Self, String> {
    }
}

#[rustfmt::skip]
impl BrpNetwork {
    #[must_use]
    pub fn peer_args(&self, username: &str, window: (i32, i32)) -> Vec<String> { self.peer_args_with_token(username, window, &self.token) }
    #[must_use]
    pub fn display_name(&self) -> Option<&str> { self.display.as_ref().map(|display| display.name.as_str()) }
    #[must_use]
    pub fn recording(&self, test_name: &str) -> core_harness::RunRecording { core_harness::RunRecording::from_env(&self.run_dir, test_name, self.display_name()) }
}

impl BrpNetwork {
    #[must_use]
    pub const fn network_arg(&self) -> &'static str {
        match self.network {
            testing::Network::Mainnet => "mainnet",
            testing::Network::DirectDial => "direct-dial",
            testing::Network::Local => "local",
            testing::Network::TestNet => "testnet",
        }
    }

    #[must_use]
    pub fn testnet_gateway(&self) -> Option<freenet_node::Gateway> {
        if self.network == testing::Network::TestNet {
            self.testnet_gateway.clone()
        } else {
            None
        }
    }
}

#[atomic_delegates]
impl BrpNetwork {
    #[must_use]
    pub fn peer_args_with_token(
        &self,
        username: &str,
        window: (i32, i32),
        token: &str,
    ) -> Vec<String> {
    }
}

#[cfg(test)]
mod tests {
    use crate::testing;

    #[test]
    fn test_usage() {
        let net = testing::brp_network(testing::Network::Local, "brp-1", "/tmp/brp-test");
        assert_eq!(net.network_arg(), "local");
        let args = net.peer_args("ada", (10, 20));
        assert!(args.contains(&"--token".to_string()));
        assert!(args.contains(&"brp-1".to_string()));
        assert!(args.contains(&"10,20".to_string()));
        assert_eq!(net.display_name(), None);
        assert!(
            net.recording("probe")
                .clip_path()
                .ends_with("e2e-probe.mp4")
        );
        assert_eq!(net.testnet_gateway(), None);
        let testnet = testing::brp_network(testing::Network::TestNet, "brp-1", "/tmp/brp-test");
        assert_eq!(testnet.network_arg(), "testnet");
        assert_eq!(testnet.testnet_gateway(), None);
    }
}
