use crate::p2p;
use crate::testing;

pub fn command_frame_for<Payload: p2p::traits::Message>(
    subscriptions: &mut p2p::swarm_loop::ZoneSubscriptions,
    events: &mut Vec<p2p::Event<Payload>>,
    cmd: p2p::Command<Payload>,
) -> Option<testing::FakeWireClientFrame> {
    match cmd {
        p2p::Command::Net(command) => {
            p2p::SwarmTaskOverride::<Payload>::track_zone(&command, subscriptions);
            Some(testing::FakeWireClientFrame::Libp2pCommand(command))
        }
        p2p::Command::PublishInJoinedZone { payload } => {
            let Ok(data) = bincode::serialize(&payload) else {
                events.push(p2p::Event::Error(
                    "fake network: zone payload encode failed".to_string(),
                ));
                return None;
            };
            Some(testing::FakeWireClientFrame::JoinedZoneBytes(data))
        }
        p2p::Command::PublishToSpecificZone { zone, payload } => {
            let Ok(data) = bincode::serialize(&payload) else {
                events.push(p2p::Event::Error(
                    "fake network: zone payload encode failed".to_string(),
                ));
                return None;
            };
            Some(testing::FakeWireClientFrame::SpecificZoneBytes { zone, data })
        }
        p2p::Command::Send { peer_id, .. } => {
            tracing::warn!(
                target: "p2p",
                peer = %peer_id.as_str(),
                "fake network: Command::Send has no callers, dropping"
            );
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::command_frame_for;
    use crate::identity;
    use crate::p2p;

    #[test]
    fn test_usage() {
        let mut events = Vec::new();
        let frame = command_frame_for(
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
