use crate::swarm;

pub fn mailbox_send_payload<Payload: vocabulary::GamePayload>(
    mailbox: &swarm::TokioMailbox<Payload>,
    command: vocabulary::Outgoing<Payload>,
) {
    let result = mailbox.commands.send(command);
    result.ok();
}

#[cfg(test)]
mod tests {
    use leyline_protocols::p2p;

    use super::mailbox_send_payload;
    use crate::swarm;

    #[test]
    fn test_usage() {
        let (commands, mut received) = tokio::sync::mpsc::unbounded_channel();
        let (_sent, events) = tokio::sync::mpsc::unbounded_channel::<vocabulary::Incoming<()>>();
        let mailbox = swarm::TokioMailbox {
            commands,
            events: std::sync::Mutex::new(Some(events)),
        };
        mailbox_send_payload(
            &mailbox,
            vocabulary::Outgoing::Net(p2p::NetCommand::MeasureHistoryStore),
        );
        assert!(!mailbox.commands.is_closed());
        assert!(received.try_recv().is_ok());
    }
}
