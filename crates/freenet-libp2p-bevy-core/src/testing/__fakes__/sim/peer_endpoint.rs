use std::collections::VecDeque;

use atomic_delegate_macros::atomic_delegates;

use crate::identity;
use crate::p2p;
use crate::testing;

pub struct PeerEndpoint<Payload: p2p::traits::Message> {
    pub peer: identity::Peer,
    pub link: testing::sim::Link<Payload>,
    pub zones: p2p::swarm_loop::ZoneSubscriptions,
    pub due: VecDeque<(u64, p2p::Event<Payload>)>,
}

impl<Payload: p2p::traits::Message> PeerEndpoint<Payload> {
    #[must_use]
    pub fn try_from_slot(
        slot: &testing::EndpointSlot<Payload>,
        peer: identity::Peer,
    ) -> Option<Self> {
        let endpoint = slot.take_endpoint()?;
        Some(Self {
            peer,
            link: endpoint.link,
            zones: p2p::swarm_loop::ZoneSubscriptions::new(endpoint.game),
            due: VecDeque::new(),
        })
    }
}

#[atomic_delegates]
impl<Payload: p2p::traits::Message> PeerEndpoint<Payload> {
    pub fn flush_due(&mut self, now_step: u64) {}
}

#[rustfmt::skip]
impl<Payload: p2p::traits::Message> PeerEndpoint<Payload> {
    pub fn enqueue(&mut self, at_step: u64, event: p2p::Event<Payload>) { self.due.push_back((at_step, event)); }
}

#[cfg(test)]
mod tests {
    use super::PeerEndpoint;
    use crate::identity;
    use crate::p2p;
    use crate::plugin;
    use crate::testing;

    #[test]
    fn test_usage() {
        let slot = testing::EndpointSlot::<testing::DummyMessage>::default();
        let mut app = testing::TestApp::new();
        app.insert_resource(p2p::DriverOverride::<testing::DummyMessage>(Box::new(
            testing::Driver(slot.clone()),
        )));
        app.add_plugins(plugin::P2PPlugin(
            plugin::Config::<testing::DummyMessage>::new(
                p2p::TransportMode::Both,
                p2p::MdnsMode::Disabled,
            ),
        ));
        let mut endpoint =
            PeerEndpoint::try_from_slot(&slot, testing::peer("a", &[])).expect("endpoint");
        let event =
            p2p::Event::Libp2p(p2p::Libp2pEvent::PeerConnected(identity::PeerId::from("b")));
        endpoint.enqueue(0, event);
        endpoint.flush_due(0);
        app.update();
        let pending = app
            .world()
            .resource::<p2p::PendingEvents<testing::DummyMessage>>();
        assert!(matches!(
            pending.as_slice(),
            [p2p::Event::Libp2p(p2p::Libp2pEvent::PeerConnected(peer))]
                if peer == &identity::PeerId::from("b")
        ));
    }
}
