use crate::replica_sync;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KademliaHistoryState {
    pub is_enabled: bool,
    pub prefix: Option<vocabulary::HistoryKeyPrefix>,
    pub liveness: vocabulary::ZoneLiveness,
    pub fetch_retries: u32,
    pub max_fetch_retries: u32,
    pub per_zone_bytes: vocabulary::HistoryByteCount,
    pub record_ttl: std::time::Duration,
    pub pending_fetch: Option<replica_sync::state_machine::PendingHistoryFetch>,
}
