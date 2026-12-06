use crate::p2p;
use crate::testing;

pub fn link_send_payload<Payload: p2p::traits::Message>(
    link: &testing::sim::Link<Payload>,
    command: p2p::Command<Payload>,
) {
    let Ok(mut ends) = link.lock() else {
        return;
    };
    ends.outbox.push(command);
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;

    use super::link_send_payload;

    #[test]
    fn test_usage() {
        let mut link = testing::sim::Link::<()>::default();
        link_send_payload(
            &link,
            p2p::Command::Net(p2p::Libp2pCommand::MeasureHistoryStore),
        );
        assert_eq!(link.take_outbox().len(), 1);
    }
}
