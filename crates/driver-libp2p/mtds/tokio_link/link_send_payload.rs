use crate::swarm;
use freenet_libp2p_bevy_core::p2p;

pub fn link_send_payload<Payload: p2p::traits::Message>(
    link: &swarm::TokioLink<Payload>,
    command: p2p::Command<Payload>,
) {
    let result = link.commands.send(command);
    result.ok();
}

#[cfg(test)]
mod tests {
    use freenet_libp2p_bevy_core::p2p;

    use super::link_send_payload;
    use crate::swarm;

    #[test]
    fn test_usage() {
        let (commands, mut received) = tokio::sync::mpsc::unbounded_channel();
        let (_sent, events) = tokio::sync::mpsc::unbounded_channel::<p2p::Event<()>>();
        let link = swarm::TokioLink {
            commands,
            events: std::sync::Mutex::new(Some(events)),
        };
        link_send_payload(
            &link,
            p2p::Command::Net(p2p::NetCommand::MeasureHistoryStore),
        );
        assert!(!link.commands.is_closed());
        assert!(received.try_recv().is_ok());
    }
}
