use std::time::Duration;

use leyline_protocols::p2p;
use leyline_protocols::testing as protocols_testing;
use vocabulary;

pub async fn wait_ready_node(
    node: &mut protocols_testing::Node<protocols_testing::DummyMessage>,
    timeout: Duration,
) -> Option<vocabulary::Peer> {
    match protocols_testing::wait_for_message(
        &mut node.events,
        timeout,
        &protocols_testing::is_ready_event,
    )
    .await
    {
        Some(p2p::Event::Net(p2p::NetEvent::Ready(peer))) => Some(peer),
        _ => None,
    }
}

// no test_usage necessary
