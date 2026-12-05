use crate::p2p;
use crate::replica_sync;

const OP_LOG_SLICE_COUNT: u32 = 16;

#[must_use]
pub fn replicated_state_slice_content_hashes<A>(
    log: &replica_sync::OpLog<A>,
) -> replica_sync::ReplicaSliceContentHashes
where
    A: p2p::traits::Message,
{
    (0..OP_LOG_SLICE_COUNT)
        .map(|index| {
            let index = replica_sync::ReplicaSliceIndex(index);
            let entries = replica_sync::OpLog::entries_for_slice(log, index);
            let bytes = bincode::serialize(&entries).unwrap_or_default();
            let hash = replica_sync::ReplicaSliceContentHash::from(bytes.as_slice());
            (index, hash)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::identity;
    use crate::replica_sync;
    use crate::replica_sync::traits::ReplicatedState;

    use super::replicated_state_slice_content_hashes;

    #[test]
    fn test_usage() {
        let mut log = replica_sync::OpLog::<u32>::default();
        let author = identity::PeerId::from("a");
        let entry = log.author(&author, 0, 7);
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: 0,
            },
            &entry,
        );
        assert_eq!(replicated_state_slice_content_hashes(&log).len(), 16);
    }
}
