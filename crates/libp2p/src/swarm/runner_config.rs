use std::time::Duration;

use atomic_delegate_macros::atomic_delegates;

use crate::plugin;
use crate::swarm;
#[cfg(feature = "testing")]
use crate::testing;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerConfig {
    pub mode: plugin::TransportMode,
    pub mdns: plugin::MdnsMode,
    pub game: vocabulary::GameId,
    pub gossipsub: plugin::GossipsubConfig,
    pub ready_debounce: Duration,
}

#[atomic_delegates]
impl RunnerConfig {
    pub fn behaviour<Payload: vocabulary::GamePayload>(
        &self,
        kp: &libp2p::identity::Keypair,
        relay_client: libp2p::relay::client::Behaviour,
    ) -> Result<swarm::Behaviour<Payload>, Box<dyn std::error::Error + Send + Sync>> {
    }
    pub fn build_swarm<Payload: vocabulary::GamePayload>(
        &self,
        keypair: libp2p::identity::Keypair,
    ) -> Result<libp2p::Swarm<swarm::Behaviour<Payload>>, String> {
    }
    pub async fn run<Payload: vocabulary::GamePayload>(
        &self,
        cmd_rx: tokio::sync::mpsc::UnboundedReceiver<vocabulary::Outgoing<Payload>>,
        event_tx: tokio::sync::mpsc::UnboundedSender<vocabulary::Incoming<Payload>>,
        keypair: libp2p::identity::Keypair,
        #[cfg(feature = "testing")] test_cmd_rx: Option<
            tokio::sync::mpsc::UnboundedReceiver<testing::TestCommand>,
        >,
    ) {
    }
    pub fn spawn_runner<Payload: vocabulary::GamePayload>(
        &self,
        cmd_rx: tokio::sync::mpsc::UnboundedReceiver<vocabulary::Outgoing<Payload>>,
        event_tx: tokio::sync::mpsc::UnboundedSender<vocabulary::Incoming<Payload>>,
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
    use vocabulary;

    use crate::plugin;

    #[test]
    fn test_usage() {
        let config = RunnerConfig {
            mode: plugin::TransportMode::Both,
            mdns: plugin::MdnsMode::Disabled,
            game: vocabulary::GameId::from("test"),
            gossipsub: plugin::GossipsubConfig::default(),
            ready_debounce: std::time::Duration::from_millis(250),
        };
        assert_eq!(config.game.as_str(), "test");
        assert_eq!(config.ready_debounce, std::time::Duration::from_millis(250));
    }
}
