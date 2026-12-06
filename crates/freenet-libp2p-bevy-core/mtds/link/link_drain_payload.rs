use crate::p2p;
use crate::testing;

pub fn link_drain_payload<Payload: p2p::traits::Message>(
    link: &testing::sim::Link<Payload>,
) -> Vec<p2p::Event<Payload>> {
    let Ok(mut ends) = link.lock() else {
        return Vec::new();
    };
    std::mem::take(&mut ends.inbox)
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;

    use super::link_drain_payload;

    #[test]
    fn test_usage() {
        let mut link = testing::sim::Link::<()>::default();
        link.push_inbox([p2p::Event::Error("boom".to_string())]);
        let drained = link_drain_payload(&link);
        assert_eq!(drained.len(), 1);
    }
}
