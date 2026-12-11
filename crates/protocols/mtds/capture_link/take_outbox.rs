use crate::p2p;
use crate::testing;

pub fn take_outbox<Payload: p2p::traits::Message>(
    capture_link: &testing::CaptureLink<Payload>,
) -> Vec<p2p::Command<Payload>> {
    let Ok(mut ends) = capture_link.lock() else {
        return Vec::new();
    };
    let (outbox, _inbox) = &mut *ends;
    std::mem::take(outbox)
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::p2p::traits::Link;
    use crate::testing;

    use super::take_outbox;

    #[test]
    fn test_usage() {
        let mut capture_link = testing::CaptureLink::<()>::default();
        capture_link.send(p2p::Command::Net(p2p::NetCommand::MeasureHistoryStore));
        let outbox = take_outbox(&capture_link);
        assert_eq!(outbox.len(), 1);
    }
}
