use std::time::Duration;

use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::testing as core_testing;

pub async fn wait_ready_node(
    node: &mut core_testing::Node<core_testing::DummyMessage>,
    timeout: Duration,
) -> Option<identity::Peer> {
    match core_testing::wait_for_message(&mut node.events, timeout, &core_testing::is_ready_event)
        .await
    {
        Some(p2p::Event::Net(p2p::NetEvent::Ready(peer))) => Some(peer),
        _ => None,
    }
}

// no test_usage necessary
