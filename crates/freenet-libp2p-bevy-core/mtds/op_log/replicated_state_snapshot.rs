use crate::p2p;
use crate::replica_sync;

#[must_use]
pub fn replicated_state_snapshot<A>(log: &replica_sync::OpLog<A>) -> Vec<replica_sync::LogEntry<A>>
where
    A: p2p::traits::Message,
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
    use crate::identity;
    use crate::replica_sync;
    use crate::replica_sync::traits::ReplicatedState;

    use super::replicated_state_snapshot;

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
        assert_eq!(replicated_state_snapshot(&log).len(), 1);
    }
}
