use crate::testing;
use vocabulary;

pub fn take_outbox<Payload: vocabulary::GamePayload>(
    capture_mailbox: &testing::CaptureMailbox<Payload>,
) -> Vec<vocabulary::Outgoing<Payload>> {
    let Ok(mut ends) = capture_mailbox.lock() else {
        return Vec::new();
    };
    let (outbox, _inbox) = &mut *ends;
    std::mem::take(outbox)
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use vocabulary::Mailbox;

    use super::take_outbox;

    #[test]
    fn test_usage() {
        let mut capture_mailbox = testing::CaptureMailbox::<()>::default();
        capture_mailbox.send(vocabulary::Outgoing::Net(
            vocabulary::NetCommand::MeasureHistoryStore,
        ));
        let outbox = take_outbox(&capture_mailbox);
        assert_eq!(outbox.len(), 1);
    }
}
