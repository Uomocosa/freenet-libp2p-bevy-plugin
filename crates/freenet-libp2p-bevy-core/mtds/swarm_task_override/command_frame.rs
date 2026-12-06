use crate::p2p;
use crate::testing;

pub fn command_frame<Payload: p2p::traits::Message>(
    task: &p2p::SwarmTaskOverride<Payload>,
    subscriptions: &mut p2p::swarm_loop::ZoneSubscriptions,
    events: &mut Vec<p2p::Event<Payload>>,
    cmd: p2p::Command<Payload>,
) -> Option<testing::FakeWireClientFrame> {
    let _ = task.orchestrator_port;
    p2p::SwarmTaskOverride::<Payload>::command_frame_for(subscriptions, events, cmd)
}

#[cfg(test)]
mod tests {
    use super::command_frame;
    use crate::identity;
    use crate::p2p;

    #[test]
    fn test_usage() {
        let task = p2p::SwarmTaskOverride::<u8> {
            orchestrator_port: 1,
            peer: identity::Peer {
                id: identity::PeerId::from("peer"),
                addrs: Vec::new(),
            },
            marker: std::marker::PhantomData,
        };
        let mut events = Vec::new();
        let frame = command_frame(
            &task,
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
