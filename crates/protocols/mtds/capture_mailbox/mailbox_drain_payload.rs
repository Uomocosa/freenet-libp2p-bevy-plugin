use crate::testing;
use vocabulary;

pub fn mailbox_drain_payload<Payload: vocabulary::GamePayload>(
    capture_mailbox: &testing::CaptureMailbox<Payload>,
) -> Vec<vocabulary::Incoming<Payload>> {
    let Ok(mut ends) = capture_mailbox.lock() else {
        return Vec::new();
    };
    let (_outbox, inbox) = &mut *ends;
    std::mem::take(inbox)
}

#[cfg(test)]
mod tests {

    use crate::testing;

    use super::mailbox_drain_payload;

    #[test]
    fn test_usage() {
        let mut capture_mailbox = testing::CaptureMailbox::<()>::default();
        capture_mailbox.push_inbox([vocabulary::Incoming::Error("boom".to_string())]);
        let drained = mailbox_drain_payload(&capture_mailbox);
        assert_eq!(drained.len(), 1);
    }
}
