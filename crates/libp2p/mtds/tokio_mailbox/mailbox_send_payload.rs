use crate::swarm;
use vocabulary;

pub fn mailbox_send_payload<Payload: vocabulary::GamePayload>(
    mailbox: &swarm::TokioMailbox<Payload>,
    outgoing: vocabulary::Outgoing<Payload>,
) {
    let result = mailbox.commands.send(outgoing);
    result.ok();
}

#[cfg(test)]
mod tests {

    use super::mailbox_send_payload;
    use crate::swarm;
    use vocabulary;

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
            vocabulary::Outgoing::Net(vocabulary::NetCommand::MeasureHistoryStore),
        );
        assert!(!mailbox.commands.is_closed());
        assert!(received.try_recv().is_ok());
    }
}
