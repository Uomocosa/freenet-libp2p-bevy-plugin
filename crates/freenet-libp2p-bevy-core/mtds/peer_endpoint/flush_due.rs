use std::collections::VecDeque;

use crate::p2p;
use crate::testing;

pub fn flush_due<Payload: p2p::traits::Message>(
    endpoint: &mut testing::PeerEndpoint<Payload>,
    now_step: u64,
) {
    let mut remaining = VecDeque::new();
    while let Some((at_step, event)) = endpoint.due.pop_front() {
        if at_step <= now_step {
            endpoint.ends.events.send(event).ok();
        } else {
            remaining.push_back((at_step, event));
        }
    }
    endpoint.due = remaining;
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
        let (_commands, command_rx) = tokio::sync::mpsc::unbounded_channel();
        let (_libp2p_commands, libp2p_rx) = tokio::sync::mpsc::unbounded_channel();
        let (events, mut events_rx) = tokio::sync::mpsc::unbounded_channel();
        *slot.lock().unwrap() = Some(p2p::DriverEnds {
            commands: command_rx,
            libp2p_commands: libp2p_rx,
            events,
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
        let received = events_rx.try_recv().expect("due event");
        assert!(matches!(
            received,
            p2p::Event::Libp2p(p2p::Libp2pEvent::PeerConnected(peer))
                if peer == identity::PeerId::from("b")
        ));
        assert_eq!(endpoint.due.len(), 1);
        assert!(events_rx.try_recv().is_err());
    }
}
