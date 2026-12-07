use libp2p::identity::Keypair;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::task::JoinHandle;

use crate::swarm;
#[cfg(feature = "testing")]
use crate::testing;
use freenet_libp2p_bevy_core::p2p;

#[must_use]
pub fn spawn_runner<Payload: p2p::traits::Message>(
    config: &swarm::RunnerConfig,
    cmd_rx: UnboundedReceiver<p2p::Command<Payload>>,
    event_tx: UnboundedSender<p2p::Event<Payload>>,
    keypair: Keypair,
    #[cfg(feature = "testing")] test_cmd_rx: Option<UnboundedReceiver<testing::TestCommand>>,
) -> JoinHandle<()> {
    let config = config.clone();
    let task = async move {
        config
            .run(
                cmd_rx,
                event_tx,
                keypair,
                #[cfg(feature = "testing")]
                test_cmd_rx,
            )
            .await;
    };
    tokio::spawn(task)
}

#[cfg(test)]
mod tests {
    use super::spawn_runner;
    use crate::plugin;
    use crate::swarm;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;

    #[tokio::test]
    async fn test_usage() {
        let (_cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
        let (event_tx, mut event_rx) = tokio::sync::mpsc::unbounded_channel();
        let keypair = libp2p::identity::Keypair::generate_ed25519();
        let config = swarm::RunnerConfig {
            mode: plugin::TransportMode::Both,
            mdns: plugin::MdnsMode::Disabled,
            game: identity::GameId::from("test"),
            gossipsub: plugin::GossipsubConfig::default(),
            ready_debounce: std::time::Duration::from_millis(250),
        };
        #[cfg(feature = "testing")]
        let handle = spawn_runner::<()>(&config, cmd_rx, event_tx, keypair, None);
        #[cfg(not(feature = "testing"))]
        let handle = spawn_runner::<()>(&config, cmd_rx, event_tx, keypair);
        let found = tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while let Some(event) = event_rx.recv().await {
                if matches!(event, p2p::Event::Net(p2p::NetEvent::Ready(_))) {
                    break;
                }
            }
        })
        .await;
        handle.abort();
        assert!(found.is_ok());
        assert!(handle.await.expect_err("aborted runner").is_cancelled());
    }
}
