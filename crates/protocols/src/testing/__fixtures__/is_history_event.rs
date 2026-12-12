use vocabulary;

#[must_use]
pub const fn is_history_event<Payload>(event: &vocabulary::Incoming<Payload>) -> bool {
    matches!(
        event,
        vocabulary::Incoming::Net(
            vocabulary::NetEvent::HistoryRecordStored { .. }
                | vocabulary::NetEvent::HistoryRecordPutFailed { .. }
                | vocabulary::NetEvent::HistoryRecordFound { .. }
                | vocabulary::NetEvent::HistoryRecordNotFound { .. }
                | vocabulary::NetEvent::HistoryStoreMeasured { .. }
        )
    )
}

#[cfg(test)]
mod tests {

    use crate::testing;

    use super::is_history_event;

    #[test]
    fn test_usage() {
        assert!(is_history_event::<u8>(&vocabulary::Incoming::Net(
            vocabulary::NetEvent::HistoryRecordStored {
                id: testing::manifest("abc")
            }
        )));
        assert!(!is_history_event::<u8>(&vocabulary::Incoming::Error(
            "e".to_string()
        )));
    }
}
