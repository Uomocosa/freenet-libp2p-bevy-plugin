use std::time::Duration;

use atomic_delegate_macros::atomic_delegates;

use crate::plugin;
use crate::swarm;
#[cfg(feature = "testing")]
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerConfig {
    pub mode: plugin::TransportMode,
    pub mdns: plugin::MdnsMode,
    pub game: identity::GameId,
    pub gossipsub: plugin::GossipsubConfig,
    pub ready_debounce: Duration,
}

#[atomic_delegates]
impl RunnerConfig {
    pub fn behaviour<Payload: p2p::traits::Message>(
        &self,
        kp: &libp2p::identity::Keypair,
        relay_client: libp2p::relay::client::Behaviour,
    ) -> Result<swarm::Behaviour<Payload>, Box<dyn std::error::Error + Send + Sync>> {
    }
    pub fn build_swarm<Payload: p2p::traits::Message>(
        &self,
        keypair: libp2p::identity::Keypair,
    ) -> Result<libp2p::Swarm<swarm::Behaviour<Payload>>, String> {
    }
    pub async fn run<Payload: p2p::traits::Message>(
        &self,
        cmd_rx: tokio::sync::mpsc::UnboundedReceiver<p2p::Command<Payload>>,
        event_tx: tokio::sync::mpsc::UnboundedSender<p2p::Event<Payload>>,
        keypair: libp2p::identity::Keypair,
        #[cfg(feature = "testing")] test_cmd_rx: Option<
            tokio::sync::mpsc::UnboundedReceiver<testing::TestCommand>,
        >,
    ) {
    }
    pub fn spawn_runner<Payload: p2p::traits::Message>(
        &self,
        cmd_rx: tokio::sync::mpsc::UnboundedReceiver<p2p::Command<Payload>>,
        event_tx: tokio::sync::mpsc::UnboundedSender<p2p::Event<Payload>>,
        keypair: libp2p::identity::Keypair,
        #[cfg(feature = "testing")] test_cmd_rx: Option<
            tokio::sync::mpsc::UnboundedReceiver<testing::TestCommand>,
        >,
    ) -> tokio::task::JoinHandle<()> {
    }
}

#[cfg(test)]
mod tests {
    use super::RunnerConfig;
    use freenet_libp2p_bevy_core::identity;

    use crate::plugin;

    #[test]
    fn test_usage() {
        let config = RunnerConfig {
            mode: plugin::TransportMode::Both,
            mdns: plugin::MdnsMode::Disabled,
            game: identity::GameId::from("test"),
            gossipsub: plugin::GossipsubConfig::default(),
            ready_debounce: std::time::Duration::from_millis(250),
        };
        assert_eq!(config.game.as_str(), "test");
        assert_eq!(config.ready_debounce, std::time::Duration::from_millis(250));
    }
}
