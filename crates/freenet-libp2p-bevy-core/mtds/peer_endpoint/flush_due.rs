use std::collections::VecDeque;

use crate::p2p;
use crate::testing;

pub fn flush_due<Payload: p2p::traits::Message>(
    endpoint: &mut testing::PeerEndpoint<Payload>,
    now_step: u64,
) {
    let mut remaining = VecDeque::new();
    let mut due = Vec::new();
    while let Some((at_step, event)) = endpoint.due.pop_front() {
        if at_step <= now_step {
            due.push(event);
        } else {
            remaining.push_back((at_step, event));
        }
    }
    endpoint.due = remaining;
    endpoint.link.push_inbox(due);
}

#[cfg(test)]
mod tests {
    use super::flush_due;
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let slot = testing::EndpointSlot::<testing::DummyMessage>::default();
        *slot.lock().unwrap() = Some(testing::sim::Endpoint {
            link: testing::sim::Link::default(),
            game: identity::GameId::from("game"),
        });
        let mut endpoint =
            testing::PeerEndpoint::try_from_slot(&slot, testing::peer("a", &[])).expect("endpoint");
        let due = p2p::Event::Libp2p(p2p::Libp2pEvent::PeerConnected(identity::PeerId::from("b")));
        let later =
            p2p::Event::Libp2p(p2p::Libp2pEvent::PeerConnected(identity::PeerId::from("c")));
        endpoint.enqueue(2, due);
        endpoint.enqueue(5, later);
        flush_due(&mut endpoint, 2);
        let received = p2p::traits::Link::drain(&mut endpoint.link);
        assert!(matches!(
            received.as_slice(),
            [p2p::Event::Libp2p(p2p::Libp2pEvent::PeerConnected(peer))]
                if peer == &identity::PeerId::from("b")
        ));
        assert_eq!(endpoint.due.len(), 1);
        assert!(p2p::traits::Link::drain(&mut endpoint.link).is_empty());
    }
}
