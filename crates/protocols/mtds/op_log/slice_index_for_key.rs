use crate::replica_sync;
use vocabulary;

const OP_LOG_SLICE_COUNT: u32 = 16;

#[must_use]
pub fn slice_index_for_key(key: &replica_sync::LogEntryKey) -> vocabulary::ReplicaSliceIndex {
    vocabulary::ReplicaSliceIndex(
        u32::try_from(
            u64::from_be_bytes(
                <[u8; 8]>::try_from(
                    &blake3::hash(&bincode::serialize(key).unwrap_or_default()).as_bytes()[..8],
                )
                .unwrap_or([0_u8; 8]),
            )
            .checked_rem(u64::from(OP_LOG_SLICE_COUNT))
            .unwrap_or_default(),
        )
        .unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use crate::replica_sync;
    use vocabulary;

    use super::slice_index_for_key;

    #[test]
    fn test_usage() {
        let key = replica_sync::LogEntryKey {
            lamport: 1,
            author: vocabulary::PeerId::from("a"),
            seq: 0,
        };
        let index = slice_index_for_key(&key);
        assert!(index.0 < 16);
    }
}
