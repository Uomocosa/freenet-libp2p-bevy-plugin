use derive_more::{Deref, From};
use serde::{Deserialize, Serialize};

/// A byte count of the stored history, as measured by the network driver.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    Deref,
    From,
)]
#[from(forward)]
pub struct HistoryByteCount(pub u64);

#[cfg(test)]
mod tests {
    use super::HistoryByteCount;

    #[test]
    fn test_usage() {
        let count = HistoryByteCount::from(3_u64);
        assert_eq!(*count, 3_u64);
    }
}
