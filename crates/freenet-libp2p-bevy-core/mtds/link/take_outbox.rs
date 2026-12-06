use crate::p2p;
use crate::testing;

pub fn take_outbox<Payload: p2p::traits::Message>(
    link: &testing::sim::Link<Payload>,
) -> Vec<p2p::Command<Payload>> {
    let Ok(mut ends) = link.lock() else {
        return Vec::new();
    };
    std::mem::take(&mut ends.outbox)
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::p2p::traits::Link;
    use crate::testing;

    use super::take_outbox;

    #[test]
    fn test_usage() {
        let mut link = testing::sim::Link::<()>::default();
        link.send(p2p::Command::Net(p2p::Libp2pCommand::MeasureHistoryStore));
        let outbox = take_outbox(&link);
        assert_eq!(outbox.len(), 1);
    }
}
