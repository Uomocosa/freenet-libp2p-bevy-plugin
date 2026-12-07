use crate::p2p;

#[must_use]
pub const fn is_ready_event<Payload>(event: &p2p::Event<Payload>) -> bool {
    matches!(event, p2p::Event::Net(p2p::NetEvent::Ready(_)))
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;

    use super::is_ready_event;

    #[test]
    fn test_usage() {
        let ready = p2p::NetEvent::Ready(testing::peer("a", &[]));
        assert!(is_ready_event::<u8>(&p2p::Event::Net(ready)));
        assert!(!is_ready_event::<u8>(&p2p::Event::Error("e".to_string())));
    }
}
