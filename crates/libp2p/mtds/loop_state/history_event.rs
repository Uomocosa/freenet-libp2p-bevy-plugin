use libp2p::kad;
use vocabulary;

pub fn history_event(result: kad::QueryResult) -> Option<vocabulary::NetEvent> {
    match result {
        kad::QueryResult::GetRecord(Ok(kad::GetRecordOk::FoundRecord(peer_record))) => {
            let record = peer_record.record;
            Some(vocabulary::NetEvent::HistoryRecordFound {
                id: vocabulary::ZoneHistoryRecordKind::parse_history_record_key(
                    record.key.as_ref(),
                )?,
                value: record.value,
            })
        }
        kad::QueryResult::GetRecord(Err(
            kad::GetRecordError::NotFound { key, .. } | kad::GetRecordError::Timeout { key },
        )) => Some(vocabulary::NetEvent::HistoryRecordNotFound {
            id: vocabulary::ZoneHistoryRecordKind::parse_history_record_key(key.as_ref())?,
        }),
        kad::QueryResult::PutRecord(Ok(kad::PutRecordOk { key })) => {
            Some(vocabulary::NetEvent::HistoryRecordStored {
                id: vocabulary::ZoneHistoryRecordKind::parse_history_record_key(key.as_ref())?,
            })
        }
        kad::QueryResult::PutRecord(Err(error)) => {
            Some(vocabulary::NetEvent::HistoryRecordPutFailed {
                id: vocabulary::ZoneHistoryRecordKind::parse_history_record_key(
                    error.key().as_ref(),
                )?,
                reason: error.to_string(),
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use libp2p::kad;

    use super::history_event;
    use vocabulary;

    #[test]
    fn test_usage() {
        let key = kad::RecordKey::new(&"zone/history/prefix/manifest");
        let result = kad::QueryResult::GetRecord(Err(kad::GetRecordError::NotFound {
            key,
            closest_peers: Vec::new(),
        }));
        assert!(matches!(
            history_event(result),
            Some(vocabulary::NetEvent::HistoryRecordNotFound { .. })
        ));
    }
}
