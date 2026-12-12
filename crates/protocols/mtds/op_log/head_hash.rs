use crate::replica_sync;
use vocabulary;

#[must_use]
pub fn head_hash<A>(log: &replica_sync::OpLog<A>) -> replica_sync::LogHeadHash
where
    A: vocabulary::GamePayload,
{
    let mut current = [0_u8; 32];
    for (key, action) in log.entries_in_order() {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&current);
        hasher.update(&bincode::serialize(key).unwrap_or_default());
        hasher.update(&bincode::serialize(action).unwrap_or_default());
        current = *hasher.finalize().as_bytes();
    }
    replica_sync::LogHeadHash(current)
}

#[cfg(test)]
mod tests {
    use crate::replica_sync;
    use crate::replica_sync::traits::ReplicatedState;
    use vocabulary;

    use super::head_hash;

    #[test]
    fn test_usage() {
        let mut log = replica_sync::OpLog::<u32>::default();
        let author = vocabulary::PeerId::from("a");
        let entry = log.author(&author, 7);
        log.apply(
            vocabulary::OpMeta {
                lamport: 1,
                author: vocabulary::Author(0),
            },
            &entry,
        );
        let hash = head_hash(&log);
        assert_ne!(*hash, [0_u8; 32]);
    }
}
