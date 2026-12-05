use serde::{Deserialize, Serialize};

use crate::identity;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpMeta {
    pub lamport: u32,
    pub author: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LogEntryKey {
    pub lamport: u32,
    pub author: identity::PeerId,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry<A> {
    pub key: LogEntryKey,
    pub action: A,
}
