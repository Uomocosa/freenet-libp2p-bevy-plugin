use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapOutcome {
    RequestChunks(Vec<vocabulary::ZoneHistoryRecordKind>),
    Snapshot {
        history_prefix: vocabulary::HistoryKeyPrefix,
        snapshot: Vec<u8>,
    },
    Ignored,
}
