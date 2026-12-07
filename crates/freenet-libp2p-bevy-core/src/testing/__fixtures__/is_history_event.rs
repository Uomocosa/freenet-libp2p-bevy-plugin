use crate::p2p;

#[must_use]
pub const fn is_history_event<Payload>(event: &p2p::Event<Payload>) -> bool {
    matches!(
        event,
        p2p::Event::Net(
            p2p::NetEvent::HistoryRecordStored { .. }
                | p2p::NetEvent::HistoryRecordPutFailed { .. }
                | p2p::NetEvent::HistoryRecordFound { .. }
                | p2p::NetEvent::HistoryRecordNotFound { .. }
                | p2p::NetEvent::HistoryStoreMeasured { .. }
        )
    )
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;

    use super::is_history_event;

    #[test]
    fn test_usage() {
        assert!(is_history_event::<u8>(&p2p::Event::Net(
            p2p::NetEvent::HistoryRecordStored {
                id: testing::manifest("abc")
            }
        )));
        assert!(!is_history_event::<u8>(&p2p::Event::Error("e".to_string())));
    }
}
