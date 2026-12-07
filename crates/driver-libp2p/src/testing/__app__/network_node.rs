use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::testing as core_testing;

#[must_use]
pub fn network_node<Payload: p2p::traits::Message>(
    game: &identity::GameId,
) -> core_testing::Node<Payload> {
    testing::network_node_with(game, plugin::TransportMode::Tcp)
}

#[cfg(test)]
mod tests {
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::testing as core_testing;

    use super::network_node;

    #[tokio::test]
    async fn test_usage() {
        let node = network_node::<core_testing::DummyMessage>(&identity::GameId::from("game"));
        assert!(!node.handle.is_finished());
        node.handle.abort();
    }
}
