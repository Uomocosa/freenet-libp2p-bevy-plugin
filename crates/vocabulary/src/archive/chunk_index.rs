use derive_more::{Deref, From};
use serde::{Deserialize, Serialize};

/// Index of a chunk within a chunked snapshot.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Deref, From,
)]
#[from(forward)]
pub struct ChunkIndex(pub u64);

#[cfg(test)]
mod tests {
    use super::ChunkIndex;

    #[test]
    fn test_usage() {
        let index = ChunkIndex::from(2_u64);
        assert_eq!(*index, 2_u64);
    }
}
