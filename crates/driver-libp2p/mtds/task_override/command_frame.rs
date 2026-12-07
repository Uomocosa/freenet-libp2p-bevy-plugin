use crate::swarm;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::testing as core_testing;

pub fn command_frame<Payload: p2p::traits::Message>(
    task: &swarm::TaskOverride<Payload>,
    subscriptions: &mut p2p::ZoneSubscriptions,
    events: &mut Vec<p2p::Event<Payload>>,
    cmd: p2p::Command<Payload>,
) -> Option<core_testing::FakeWireClientFrame> {
    let _ = task.orchestrator_port;
    core_testing::FakeWire::command_frame_for(subscriptions, events, cmd)
}

#[cfg(test)]
mod tests {
    use super::command_frame;
    use crate::swarm;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;

    #[test]
    fn test_usage() {
        let task = swarm::TaskOverride::<u8> {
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
            &mut p2p::ZoneSubscriptions::new(identity::GameId::from("game")),
            &mut events,
            p2p::Command::PublishInJoinedZone { payload: 7u8 },
        );
        assert!(matches!(
            frame,
            Some(freenet_libp2p_bevy_core::testing::FakeWireClientFrame::JoinedZoneBytes(_))
        ));
        assert!(events.is_empty());
    }
}
