use std::collections::BTreeMap;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Resource;

use crate::p2p;
use crate::replica_sync;
use vocabulary;

#[derive(Resource)]
pub struct OpLog<A>
where
    A: Send + Sync + 'static,
{
    pub entries: BTreeMap<replica_sync::LogEntryKey, A>,
    pub next_seq: u64,
    pub revision: u64,
}

impl<A> Default for OpLog<A>
where
    A: Send + Sync + 'static,
{
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
            next_seq: 0,
            revision: 0,
        }
    }
}

impl<A> replica_sync::traits::ReplicatedState for OpLog<A>
where
    A: p2p::traits::Message,
{
    type Op = replica_sync::LogEntry<A>;
    type Snapshot = Vec<replica_sync::LogEntry<A>>;

    fn apply(&mut self, meta: replica_sync::OpMeta, op: &Self::Op) {
        let key = replica_sync::LogEntryKey {
            lamport: meta.lamport,
            author: op.key.author.clone(),
            seq: op.key.seq,
        };
        let is_new = self.entries.insert(key, op.action.clone()).is_none();
        if is_new {
            self.revision = self.revision.saturating_add(1);
        }
    }

    #[rustfmt::skip]
    fn snapshot(&self) -> Self::Snapshot { self.replicated_state_snapshot() }

    fn merge(&mut self, snapshot: Self::Snapshot) {
        let mut did_insert = false;
        for entry in snapshot {
            if self.entries.contains_key(&entry.key) {
                continue;
            }
            self.entries.insert(entry.key, entry.action);
            did_insert = true;
        }
        if did_insert {
            self.revision = self.revision.saturating_add(1);
        }
    }

    #[rustfmt::skip]
    fn slice_content_hashes(&self) -> replica_sync::ReplicaSliceContentHashes { self.replicated_state_slice_content_hashes() }

    #[rustfmt::skip]
    fn slice_snapshot(&self, index: replica_sync::ReplicaSliceIndex) -> Self::Snapshot { self.entries_for_slice(index) }
}

impl<A> OpLog<A>
where
    A: Clone + Send + Sync + 'static,
{
    pub fn author(&mut self, me: &vocabulary::PeerId, action: A) -> replica_sync::LogEntry<A> {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        replica_sync::LogEntry {
            key: replica_sync::LogEntryKey {
                lamport: 0,
                author: me.clone(),
                seq,
            },
            action,
        }
    }
}

#[rustfmt::skip]
impl<A> OpLog<A>
where
    A: Send + Sync + 'static,
{
    pub fn entries_in_order(&self) -> impl Iterator<Item = (&replica_sync::LogEntryKey, &A)> {
        self.entries.iter()
    }
}

#[atomic_delegates]
impl<A> OpLog<A>
where
    A: p2p::traits::Message,
{
    pub fn head_hash(&self) -> replica_sync::LogHeadHash {}
}

#[atomic_delegates]
impl<A> OpLog<A>
where
    A: p2p::traits::Message,
{
    pub(crate) fn slice_index_for_key(
        key: &replica_sync::LogEntryKey,
    ) -> replica_sync::ReplicaSliceIndex {
    }
    pub(crate) fn entries_for_slice(
        &self,
        index: replica_sync::ReplicaSliceIndex,
    ) -> Vec<replica_sync::LogEntry<A>> {
    }
    pub(crate) fn replicated_state_snapshot(&self) -> Vec<replica_sync::LogEntry<A>> {}
    pub(crate) fn replicated_state_slice_content_hashes(
        &self,
    ) -> replica_sync::ReplicaSliceContentHashes {
    }
}

#[cfg(test)]
mod tests {
    use crate::replica_sync;
    use crate::replica_sync::traits::ReplicatedState;
    use vocabulary;

    use super::OpLog;

    #[test]
    fn test_usage() {
        let mut log = OpLog::<u32>::default();
        let author = vocabulary::PeerId::from("a");
        let entry = log.author(&author, 7);
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: vocabulary::Author(0),
            },
            &entry,
        );
        assert_eq!(log.revision, 1);
        let entries: Vec<_> = log.entries_in_order().map(|(_, action)| *action).collect();
        assert_eq!(entries, vec![7]);
    }

    #[test]
    fn applying_the_same_log_entry_twice_keeps_one_entry_and_revision_stable() {
        let mut log = OpLog::<u32>::default();
        let author = vocabulary::PeerId::from("a");
        let entry = log.author(&author, 9);
        let meta = replica_sync::OpMeta {
            lamport: 3,
            author: vocabulary::Author(0),
        };
        log.apply(meta, &entry);
        log.apply(meta, &entry);
        assert_eq!(log.revision, 1);
        let entries: Vec<_> = log
            .entries_in_order()
            .map(|(key, action)| (key.lamport, key.seq, *action))
            .collect();
        assert_eq!(entries, vec![(3, 0, 9)]);
    }

    #[test]
    fn slice_hashes_are_deterministic_regardless_of_insertion_order() {
        let a = vocabulary::PeerId::from("a");
        let b = vocabulary::PeerId::from("b");
        let mut left = OpLog::<u32>::default();
        let mut right = OpLog::<u32>::default();
        let left_a = left.author(&a, 10);
        let left_b = left.author(&b, 20);
        left.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: vocabulary::Author(1),
            },
            &left_a,
        );
        left.apply(
            replica_sync::OpMeta {
                lamport: 2,
                author: vocabulary::Author(2),
            },
            &left_b,
        );

        let right_a = replica_sync::LogEntry {
            key: replica_sync::LogEntryKey {
                lamport: 1,
                author: a,
                seq: 0,
            },
            action: 10_u32,
        };
        let right_b = replica_sync::LogEntry {
            key: replica_sync::LogEntryKey {
                lamport: 2,
                author: b,
                seq: 1,
            },
            action: 20_u32,
        };
        right.apply(
            replica_sync::OpMeta {
                lamport: 2,
                author: vocabulary::Author(2),
            },
            &right_b,
        );
        right.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: vocabulary::Author(1),
            },
            &right_a,
        );

        assert_eq!(left.slice_content_hashes(), right.slice_content_hashes());
        assert_eq!(left.snapshot(), right.snapshot());
    }

    #[test]
    fn head_hash_is_equal_for_same_entries_inserted_in_different_orders() {
        let a = vocabulary::PeerId::from("a");
        let b = vocabulary::PeerId::from("b");
        let mut left = OpLog::<u32>::default();
        let mut right = OpLog::<u32>::default();
        let left_a = left.author(&a, 10);
        let left_b = left.author(&b, 20);
        left.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: vocabulary::Author(1),
            },
            &left_a,
        );
        left.apply(
            replica_sync::OpMeta {
                lamport: 2,
                author: vocabulary::Author(2),
            },
            &left_b,
        );

        let right_a = replica_sync::LogEntry {
            key: replica_sync::LogEntryKey {
                lamport: 1,
                author: a.clone(),
                seq: 0,
            },
            action: 10_u32,
        };
        let right_b = replica_sync::LogEntry {
            key: replica_sync::LogEntryKey {
                lamport: 2,
                author: b.clone(),
                seq: 1,
            },
            action: 20_u32,
        };
        right.apply(
            replica_sync::OpMeta {
                lamport: 2,
                author: vocabulary::Author(2),
            },
            &right_b,
        );
        right.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: vocabulary::Author(1),
            },
            &right_a,
        );

        assert_eq!(left.head_hash(), right.head_hash());

        let extra = right.author(&a, 30);
        right.apply(
            replica_sync::OpMeta {
                lamport: 3,
                author: vocabulary::Author(1),
            },
            &extra,
        );
        assert_ne!(left.head_hash(), right.head_hash());
    }
}
