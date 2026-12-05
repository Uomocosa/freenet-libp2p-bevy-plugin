use std::collections::VecDeque;

use atomic_delegate_macros::atomic_delegates;

use crate::identity;
use crate::p2p;
use crate::testing;

pub struct PeerEndpoint<Payload: p2p::traits::Message> {
    pub peer: identity::Peer,
    pub game: identity::GameId,
    pub ends: p2p::DriverEnds<Payload>,
    pub zones: p2p::swarm_loop::ZoneSubscriptions,
    pub due: VecDeque<(u64, p2p::Event<Payload>)>,
}

impl<Payload: p2p::traits::Message> PeerEndpoint<Payload> {
    #[must_use]
    pub fn try_from_slot(
        slot: &testing::EndpointSlot<Payload>,
        peer: identity::Peer,
    ) -> Option<Self> {
        let ends = slot.take_ends()?;
        let game = ends.game.clone();
        Some(Self {
            peer,
            game: game.clone(),
            ends,
            zones: p2p::swarm_loop::ZoneSubscriptions::new(game),
            due: VecDeque::new(),
        })
    }
}

#[atomic_delegates]
impl<Payload: p2p::traits::Message> PeerEndpoint<Payload> {
    #[must_use]
    pub fn drain_commands(&mut self) -> (Vec<p2p::Command<Payload>>, Vec<p2p::Libp2pCommand>) {}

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

    #[test]
    fn both_command_receivers_are_drained() {
        let slot = testing::EndpointSlot::<testing::DummyMessage>::default();
        let (command_tx, command_rx) = tokio::sync::mpsc::unbounded_channel();
        let (libp2p_tx, libp2p_rx) = tokio::sync::mpsc::unbounded_channel();
        let (events, _events_rx) = tokio::sync::mpsc::unbounded_channel();
        *slot.lock().unwrap() = Some(p2p::DriverEnds {
            commands: command_rx,
            libp2p_commands: libp2p_rx,
            events,
            game: identity::GameId::from("game"),
        });
        let mut endpoint =
            PeerEndpoint::try_from_slot(&slot, testing::peer("a", &[])).expect("endpoint");
        command_tx
            .send(p2p::Command::Net(p2p::Libp2pCommand::MeasureHistoryStore))
            .unwrap();
        libp2p_tx
            .send(p2p::Libp2pCommand::MeasureHistoryStore)
            .unwrap();
        let (commands, libp2p_commands) = endpoint.drain_commands();
        assert!(matches!(commands.as_slice(), [p2p::Command::Net(_)]));
        assert_eq!(
            libp2p_commands,
            vec![p2p::Libp2pCommand::MeasureHistoryStore]
        );
    }
}
