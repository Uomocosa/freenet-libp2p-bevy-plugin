use crate::plugin;
use crate::testing;
use leyline_protocols::p2p;
use leyline_protocols::testing as protocols_testing;
use vocabulary;

#[must_use]
pub fn network_node<Payload: p2p::traits::Message>(
    game: &vocabulary::GameId,
) -> protocols_testing::Node<Payload> {
    testing::network_node_with(game, plugin::TransportMode::Tcp)
}

#[cfg(test)]
mod tests {
    use leyline_protocols::testing as protocols_testing;
    use vocabulary;

    use super::network_node;

    #[tokio::test]
    async fn test_usage() {
        let node =
            network_node::<protocols_testing::DummyMessage>(&vocabulary::GameId::from("game"));
        assert!(!node.handle.is_finished());
        node.handle.abort();
    }
}
