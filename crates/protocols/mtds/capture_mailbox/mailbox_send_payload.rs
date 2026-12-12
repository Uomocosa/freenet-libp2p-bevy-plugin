use crate::testing;
use vocabulary;

pub fn mailbox_send_payload<Payload: vocabulary::GamePayload>(
    capture_mailbox: &testing::CaptureMailbox<Payload>,
    command: vocabulary::Outgoing<Payload>,
) {
    let Ok(mut ends) = capture_mailbox.lock() else {
        return;
    };
    let (outbox, _inbox) = &mut *ends;
    outbox.push(command);
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;

    use super::mailbox_send_payload;

    #[test]
    fn test_usage() {
        let mut capture_mailbox = testing::CaptureMailbox::<()>::default();
        mailbox_send_payload(
            &capture_mailbox,
            vocabulary::Outgoing::Net(p2p::NetCommand::MeasureHistoryStore),
        );
        assert_eq!(capture_mailbox.take_outbox().len(), 1);
    }
}
