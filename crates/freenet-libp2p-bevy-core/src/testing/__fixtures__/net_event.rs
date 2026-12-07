use crate::p2p;

#[must_use]
pub fn net_event<Payload>(event: p2p::Event<Payload>) -> Option<p2p::NetEvent> {
    match event {
        p2p::Event::Net(event) => Some(event),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;

    use super::net_event;

    #[test]
    fn test_usage() {
        let ready = p2p::NetEvent::Ready(testing::peer("a", &[]));
        assert_eq!(net_event::<u8>(p2p::Event::Net(ready.clone())), Some(ready));
        assert_eq!(net_event::<u8>(p2p::Event::Error("e".to_string())), None);
    }
}
