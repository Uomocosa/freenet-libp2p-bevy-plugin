use crate::plugin;
use crate::swarm;
use leyline_protocols::p2p;
use leyline_protocols::testing as protocols_testing;
use vocabulary;

#[must_use]
pub fn network_node_with<Payload: p2p::traits::Message>(
    game: &vocabulary::GameId,
    mode: plugin::TransportMode,
) -> protocols_testing::Node<Payload> {
    let (commands, command_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, events) = tokio::sync::mpsc::unbounded_channel();
    let config = swarm::RunnerConfig {
        mode,
        mdns: plugin::MdnsMode::Disabled,
        game: game.clone(),
        gossipsub: plugin::GossipsubConfig {
            heartbeat: std::time::Duration::from_millis(10),
            ..plugin::GossipsubConfig::default()
        },
        ready_debounce: std::time::Duration::from_millis(10),
    };
    let handle = config.spawn_runner::<Payload>(
        command_rx,
        event_tx,
        libp2p::identity::Keypair::generate_ed25519(),
        None,
    );
    protocols_testing::Node {
        commands,
        events,
        handle,
    }
}

#[cfg(test)]
mod tests {
    use leyline_protocols::testing as protocols_testing;
    use vocabulary;

    use super::network_node_with;
    use crate::plugin;

    #[tokio::test]
    async fn test_usage() {
        let node = network_node_with::<protocols_testing::DummyMessage>(
            &vocabulary::GameId::from("game"),
            plugin::TransportMode::Tcp,
        );
        assert!(!node.handle.is_finished());
        node.handle.abort();
    }
}
