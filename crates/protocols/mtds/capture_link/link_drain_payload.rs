use crate::p2p;
use crate::testing;

pub fn link_drain_payload<Payload: p2p::traits::Message>(
    capture_link: &testing::CaptureLink<Payload>,
) -> Vec<p2p::Event<Payload>> {
    let Ok(mut ends) = capture_link.lock() else {
        return Vec::new();
    };
    let (_outbox, inbox) = &mut *ends;
    std::mem::take(inbox)
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;

    use super::link_drain_payload;

    #[test]
    fn test_usage() {
        let mut capture_link = testing::CaptureLink::<()>::default();
        capture_link.push_inbox([p2p::Event::Error("boom".to_string())]);
        let drained = link_drain_payload(&capture_link);
        assert_eq!(drained.len(), 1);
    }
}
