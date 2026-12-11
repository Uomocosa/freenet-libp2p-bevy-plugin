use crate::p2p;
use crate::testing;

pub fn link_send_payload<Payload: p2p::traits::Message>(
    capture_link: &testing::CaptureLink<Payload>,
    command: p2p::Command<Payload>,
) {
    let Ok(mut ends) = capture_link.lock() else {
        return;
    };
    let (outbox, _inbox) = &mut *ends;
    outbox.push(command);
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;

    use super::link_send_payload;

    #[test]
    fn test_usage() {
        let mut capture_link = testing::CaptureLink::<()>::default();
        link_send_payload(
            &capture_link,
            p2p::Command::Net(p2p::NetCommand::MeasureHistoryStore),
        );
        assert_eq!(capture_link.take_outbox().len(), 1);
    }
}
