use std::time::Duration;

use bevy::prelude::Resource;

use vocabulary;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoryConfig {
    pub write_interval: Duration,
    pub record_ttl: Duration,
    pub per_zone_bytes: vocabulary::HistoryByteCount,
    pub max_fetch_retries: u32,
}

impl Default for HistoryConfig {
    fn default() -> Self {
        Self {
            write_interval: Duration::from_secs(30),
            record_ttl: Duration::from_secs(90),
            per_zone_bytes: vocabulary::HistoryByteCount::from(64u64 * 1024 * 1024),
            max_fetch_retries: 3,
        }
    }
}
