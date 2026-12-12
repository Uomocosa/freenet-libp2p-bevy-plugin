use crate::testing;
use vocabulary;

pub fn push_inbox<Payload: vocabulary::GamePayload>(
    capture_mailbox: &testing::CaptureMailbox<Payload>,
    events: impl IntoIterator<Item = vocabulary::Incoming<Payload>>,
) {
    if let Ok(mut ends) = capture_mailbox.lock() {
        let (_outbox, inbox) = &mut *ends;
        inbox.extend(events);
    }
}

#[cfg(test)]
mod tests {

    use crate::testing;
    use vocabulary::Mailbox;

    use super::push_inbox;

    #[test]
    fn test_usage() {
        let mut capture_mailbox = testing::CaptureMailbox::<()>::default();
        push_inbox(
            &capture_mailbox,
            [vocabulary::Incoming::Error("boom".to_string())],
        );
        assert_eq!(capture_mailbox.drain().len(), 1);
    }
}
