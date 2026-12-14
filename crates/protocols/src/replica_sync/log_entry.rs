use serde::{Deserialize, Serialize};

use crate::replica_sync;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry<A> {
    pub key: replica_sync::LogEntryKey,
    pub action: A,
}
