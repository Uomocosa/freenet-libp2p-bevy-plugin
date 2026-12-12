use crate::testing;
use vocabulary;

pub fn mailbox_send_payload<Payload: vocabulary::GamePayload>(
    capture_mailbox: &testing::CaptureMailbox<Payload>,
    outgoing: vocabulary::Outgoing<Payload>,
) {
    let Ok(mut ends) = capture_mailbox.lock() else {
        return;
    };
    let (outbox, _inbox) = &mut *ends;
    outbox.push(outgoing);
}

#[cfg(test)]
mod tests {
    use crate::testing;

    use super::mailbox_send_payload;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut capture_mailbox = testing::CaptureMailbox::<()>::default();
        mailbox_send_payload(
            &capture_mailbox,
            vocabulary::Outgoing::Net(vocabulary::NetCommand::MeasureHistoryStore),
        );
        assert_eq!(capture_mailbox.take_outbox().len(), 1);
    }
}
