use crate::p2p;

pub fn link_send_payload<Payload: p2p::traits::Message>(
    link: &p2p::TokioLink<Payload>,
    command: p2p::Command<Payload>,
) {
    let result = link.commands.send(command);
    result.ok();
}

#[cfg(test)]
mod tests {
    use crate::p2p;

    use super::link_send_payload;

    #[test]
    fn test_usage() {
        let (commands, mut received) = tokio::sync::mpsc::unbounded_channel();
        let (_sent, events) = tokio::sync::mpsc::unbounded_channel::<p2p::Event<()>>();
        let (libp2p_tx, _libp2p_rx) = tokio::sync::mpsc::unbounded_channel();
        let link = p2p::TokioLink {
            commands,
            events: std::sync::Mutex::new(Some(events)),
            _libp2p_command_sender_keepalive: libp2p_tx,
        };
        link_send_payload(
            &link,
            p2p::Command::Net(p2p::Libp2pCommand::MeasureHistoryStore),
        );
        assert!(!link.commands.is_closed());
        assert!(received.try_recv().is_ok());
    }
}
