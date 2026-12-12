use vocabulary;

#[must_use]
pub fn net_event<Payload>(event: vocabulary::Incoming<Payload>) -> Option<vocabulary::NetEvent> {
    match event {
        vocabulary::Incoming::Net(event) => Some(event),
        _ => None,
    }
}

#[cfg(test)]
mod tests {

    use crate::testing;

    use super::net_event;

    #[test]
    fn test_usage() {
        let ready = vocabulary::NetEvent::Ready(testing::peer("a", &[]));
        assert_eq!(
            net_event::<u8>(vocabulary::Incoming::Net(ready.clone())),
            Some(ready)
        );
        assert_eq!(
            net_event::<u8>(vocabulary::Incoming::Error("e".to_string())),
            None
        );
    }
}
