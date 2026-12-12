use crate::p2p;
use crate::replica_sync;

#[must_use]
pub fn entries_for_slice<A>(
    log: &replica_sync::OpLog<A>,
    index: replica_sync::ReplicaSliceIndex,
) -> Vec<replica_sync::LogEntry<A>>
where
    A: p2p::traits::Message,
{
    log.entries
        .iter()
        .filter(|(key, _)| replica_sync::OpLog::<A>::slice_index_for_key(key) == index)
        .map(|(key, action)| replica_sync::LogEntry {
            key: key.clone(),
            action: action.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::replica_sync;
    use crate::replica_sync::traits::ReplicatedState;
    use vocabulary;

    use super::entries_for_slice;

    #[test]
    fn test_usage() {
        let mut log = replica_sync::OpLog::<u32>::default();
        let author = vocabulary::PeerId::from("a");
        let entry = log.author(&author, 7);
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: vocabulary::Author(0),
            },
            &entry,
        );
        let key = replica_sync::LogEntryKey {
            lamport: 1,
            author,
            seq: 0,
        };
        let index = replica_sync::OpLog::<u32>::slice_index_for_key(&key);
        let entries = entries_for_slice(&log, index);
        assert_eq!(entries.len(), 1);
    }
}
