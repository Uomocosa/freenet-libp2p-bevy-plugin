use derive_more::{Deref, Display, From};
use serde::{Deserialize, Serialize};

/// DHT record key for a zone history entry.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Deref, Display, From,
)]
#[from(forward)]
pub struct HistoryRecordKey(pub String);

#[rustfmt::skip]
impl AsRef<[u8]> for HistoryRecordKey {
    fn as_ref(&self) -> &[u8] { self.as_bytes() }
}

#[cfg(test)]
mod tests {
    use super::HistoryRecordKey;

    #[test]
    fn test_usage() {
        let key = HistoryRecordKey::from("zone/history/abc/manifest");
        assert_eq!(key.as_str(), "zone/history/abc/manifest");
        assert_eq!(key.as_ref(), b"zone/history/abc/manifest");
    }
}
