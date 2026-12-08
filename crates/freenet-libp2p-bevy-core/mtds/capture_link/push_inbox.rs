use crate::p2p;
use crate::testing;

pub fn push_inbox<Payload: p2p::traits::Message>(
    capture_link: &testing::CaptureLink<Payload>,
    events: impl IntoIterator<Item = p2p::Event<Payload>>,
) {
    if let Ok(mut ends) = capture_link.lock() {
        let (_outbox, inbox) = &mut *ends;
        inbox.extend(events);
    }
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::p2p::traits::Link;
    use crate::testing;

    use super::push_inbox;

    #[test]
    fn test_usage() {
        let mut capture_link = testing::CaptureLink::<()>::default();
        push_inbox(&capture_link, [p2p::Event::Error("boom".to_string())]);
        assert_eq!(capture_link.drain().len(), 1);
    }
}
