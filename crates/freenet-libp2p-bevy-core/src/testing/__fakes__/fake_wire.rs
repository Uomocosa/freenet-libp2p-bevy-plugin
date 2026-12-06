use atomic_delegate_macros::atomic_delegates;

use crate::p2p;
use crate::testing;

#[derive(Debug, Clone, Copy)]
pub struct FakeWire;

#[atomic_delegates]
impl FakeWire {
    pub(crate) fn command_frame_for<Payload: p2p::traits::Message>(
        subscriptions: &mut p2p::swarm_loop::ZoneSubscriptions,
        events: &mut Vec<p2p::Event<Payload>>,
        cmd: p2p::Command<Payload>,
    ) -> Option<testing::FakeWireClientFrame> {
    }
    pub(crate) fn track_zone(
        command: &p2p::NetCommand,
        subscriptions: &mut p2p::swarm_loop::ZoneSubscriptions,
    ) {
    }
    pub(crate) fn server_event<Payload: p2p::traits::Message>(
        subscriptions: &p2p::swarm_loop::ZoneSubscriptions,
        event: p2p::Libp2pEvent,
    ) -> p2p::Event<Payload> {
    }
}

#[cfg(test)]
mod tests {
    use super::FakeWire;
    use crate::identity;
    use crate::p2p;

    #[test]
    fn test_usage() {
        let mut events = Vec::new();
        let frame = FakeWire::command_frame_for(
            &mut p2p::swarm_loop::ZoneSubscriptions::new(identity::GameId::from("game")),
            &mut events,
            p2p::Command::PublishInJoinedZone { payload: 7u8 },
        );
        assert!(matches!(
            frame,
            Some(crate::testing::FakeWireClientFrame::JoinedZoneBytes(_))
        ));
        assert!(events.is_empty());
    }
}
