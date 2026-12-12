use vocabulary;

#[must_use]
pub const fn is_ready_event<Payload>(event: &vocabulary::Incoming<Payload>) -> bool {
    matches!(
        event,
        vocabulary::Incoming::Net(vocabulary::NetEvent::Ready(_))
    )
}

#[cfg(test)]
mod tests {

    use crate::testing;

    use super::is_ready_event;

    #[test]
    fn test_usage() {
        let ready = vocabulary::NetEvent::Ready(testing::peer("a", &[]));
        assert!(is_ready_event::<u8>(&vocabulary::Incoming::Net(ready)));
        assert!(!is_ready_event::<u8>(&vocabulary::Incoming::Error(
            "e".to_string()
        )));
    }
}
