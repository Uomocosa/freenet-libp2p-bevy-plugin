use crate::replica_sync;
use vocabulary;

#[must_use]
pub fn replicated_state_snapshot<A>(log: &replica_sync::OpLog<A>) -> Vec<replica_sync::LogEntry<A>>
where
    A: vocabulary::GamePayload,
{
    log.entries
        .iter()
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

    use super::replicated_state_snapshot;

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
        assert_eq!(replicated_state_snapshot(&log).len(), 1);
    }
}
