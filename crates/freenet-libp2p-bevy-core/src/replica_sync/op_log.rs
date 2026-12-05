use std::collections::BTreeMap;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Resource;

use crate::identity;
use crate::p2p;
use crate::replica_sync;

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
    pub fn author(&mut self, me: &identity::PeerId, action: A) -> replica_sync::LogEntry<A> {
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
    use crate::identity;
    use crate::replica_sync;
    use crate::replica_sync::traits::ReplicatedState;

    use super::OpLog;

    #[test]
    fn test_usage() {
        let mut log = OpLog::<u32>::default();
        let author = identity::PeerId::from("a");
        let entry = log.author(&author, 7);
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: 0,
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
        let author = identity::PeerId::from("a");
        let entry = log.author(&author, 9);
        let meta = replica_sync::OpMeta {
            lamport: 3,
            author: 0,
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
        let a = identity::PeerId::from("a");
        let b = identity::PeerId::from("b");
        let mut left = OpLog::<u32>::default();
        let mut right = OpLog::<u32>::default();
        let left_a = left.author(&a, 10);
        let left_b = left.author(&b, 20);
        left.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: 1,
            },
            &left_a,
        );
        left.apply(
            replica_sync::OpMeta {
                lamport: 2,
                author: 2,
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
                author: 2,
            },
            &right_b,
        );
        right.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: 1,
            },
            &right_a,
        );

        assert_eq!(left.slice_content_hashes(), right.slice_content_hashes());
        assert_eq!(left.snapshot(), right.snapshot());
    }

    #[test]
    fn head_hash_is_equal_for_same_entries_inserted_in_different_orders() {
        let a = identity::PeerId::from("a");
        let b = identity::PeerId::from("b");
        let mut left = OpLog::<u32>::default();
        let mut right = OpLog::<u32>::default();
        let left_a = left.author(&a, 10);
        let left_b = left.author(&b, 20);
        left.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: 1,
            },
            &left_a,
        );
        left.apply(
            replica_sync::OpMeta {
                lamport: 2,
                author: 2,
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
                author: 2,
            },
            &right_b,
        );
        right.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: 1,
            },
            &right_a,
        );

        assert_eq!(left.head_hash(), right.head_hash());

        let extra = right.author(&a, 30);
        right.apply(
            replica_sync::OpMeta {
                lamport: 3,
                author: 1,
            },
            &extra,
        );
        assert_ne!(left.head_hash(), right.head_hash());
    }
}

#[cfg(test)]
mod sim_tests {
    use std::time::Instant;

    use crate::identity;
    use crate::replica_sync;
    use crate::replica_sync::traits::ReplicatedState;
    use crate::sealing;
    use crate::testing;

    #[rustfmt::skip]
    #[test]
    fn three_peers_author_five_actions_each_and_converge_to_identical_log() {
        #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
        struct Action { public: u32, private: Option<sealing::Sealed<u32>> }
        struct TestRng(u64);
        impl rand_core::RngCore for TestRng {
            fn next_u32(&mut self) -> u32 { u32::from_le_bytes(self.next_u64().to_le_bytes()[..4].try_into().unwrap_or([0; 4])) }
            fn next_u64(&mut self) -> u64 { let Self(s) = self; *s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1); *s }
            fn fill_bytes(&mut self, dest: &mut [u8]) { for chunk in dest.chunks_mut(8) { let v = self.next_u64().to_le_bytes(); for (slot, byte) in chunk.iter_mut().zip(v.iter()) { *slot = *byte; } } }
            fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> { self.fill_bytes(dest); Ok(()) }
        }
        impl rand_core::CryptoRng for TestRng {}

        let Some(testing::SimLogPlayers { mut net, peers, keypairs, zone: _zone }) = testing::sim_log_players::<Action>(3) else {
            panic!("sim_log_players setup failed");
        };
        let sealed_to_b = sealing::Sealed::try_from_recipient_value(&peers[1].id, &77_u32, &mut TestRng(7)).expect("seal to b");
        for round in 0..5_u32 {
            for (peer_index, peer) in peers.iter().enumerate() {
                let action = Action { public: round * 10 + u32::try_from(peer_index).unwrap_or_default(), private: (round == 0 && peer_index == 0).then(|| sealed_to_b.clone()) };
                let entry = net.app_mut(&peer.id).expect("app").world_mut().resource_mut::<replica_sync::OpLog<Action>>().author(&peer.id, action);
                net.app_mut(&peer.id).expect("app").world_mut().resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<Action>>>().send(entry);
            }
            net.step();
        }
        let converged = net.run_until(400, |net| {
            let mut logs = peers.iter().map(|peer| net.app(&peer.id).expect("app").world().resource::<replica_sync::OpLog<Action>>().snapshot());
            let Some(first) = logs.next() else { return false; };
            first.len() == 15 && logs.all(|log| log == first)
        });
        assert!(converged, "peers did not converge to identical 15-entry log");
        let logs: Vec<_> = peers.iter().map(|peer| net.app(&peer.id).expect("app").world().resource::<replica_sync::OpLog<Action>>().snapshot()).collect();
        let head_hashes: Vec<_> = peers.iter().map(|peer| net.app(&peer.id).expect("app").world().resource::<replica_sync::OpLog<Action>>().head_hash()).collect();
        assert_eq!(logs[0], logs[1]);
        assert_eq!(logs[1], logs[2]);
        assert_eq!(head_hashes[0], head_hashes[1]);
        assert_eq!(head_hashes[1], head_hashes[2]);
        let sealed = logs[1].iter().find_map(|entry| entry.action.private.clone()).expect("sealed action present");
        assert_eq!(sealed.open(&keypairs[1]).expect("b opens"), 77_u32);
        assert!(sealed.open(&keypairs[2]).is_err());
        assert!(sealed.open(&keypairs[0]).is_err());
    }

    #[rustfmt::skip]
    #[test]
    fn partitioned_peer_catches_up_after_heal_via_anti_entropy() {
        let Some(testing::SimLogPlayers {
            mut net,
            peers,
            keypairs: _keypairs,
            zone: _zone,
        }) = testing::sim_log_players::<u32>(3)
        else {
            panic!("sim_log_players setup failed");
        };
        let publish = |net: &mut testing::sim::Net<u8>, peer_id: &identity::PeerId, action| {
            let entry = net.app_mut(peer_id).expect("app").world_mut().resource_mut::<replica_sync::OpLog<u32>>().author(peer_id, action);
            net.app_mut(peer_id).expect("app").world_mut().resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<u32>>>().send(entry);
        };
        let head_hash_of = |net: &testing::sim::Net<u8>, peer_id: &identity::PeerId| {
            net.app(peer_id).expect("app").world().resource::<replica_sync::OpLog<u32>>().head_hash()
        };
        for round in 0..5_u32 {
            for (peer_index, peer) in peers.iter().enumerate() {
                publish(
                    &mut net,
                    &peer.id,
                    round * 10 + u32::try_from(peer_index).unwrap_or_default(),
                );
            }
            net.step();
        }
        assert!(net.run_until(400, |net| {
            peers.iter().all(|peer| {
                net.app(&peer.id)
                    .expect("app")
                    .world()
                    .resource::<replica_sync::OpLog<u32>>()
                    .snapshot()
                    .len()
                    == 15
            })
        }));
        for peer in [&peers[0], &peers[1]] {
            net.router.links.partition(&peer.id, &peers[2].id);
        }
        for round in 0..3_u32 {
            for (offset, peer) in [&peers[0], &peers[1]].iter().enumerate() {
                publish(
                    &mut net,
                    &peer.id,
                    100 + round * 10 + u32::try_from(offset).unwrap_or_default(),
                );
            }
            net.step();
        }
        assert!(net.run_until(400, |net| {
            let a_log = net
                .app(&peers[0].id)
                .expect("a")
                .world()
                .resource::<replica_sync::OpLog<u32>>()
                .snapshot();
            let b_log = net
                .app(&peers[1].id)
                .expect("b")
                .world()
                .resource::<replica_sync::OpLog<u32>>()
                .snapshot();
            a_log.len() == 21 && a_log == b_log
        }));
        let isolated_hash = head_hash_of(&net, &peers[2].id);
        let majority_hash = head_hash_of(&net, &peers[0].id);
        assert_ne!(isolated_hash, majority_hash);
        for peer in [&peers[0], &peers[1]] {
            net.router.links.heal(&peer.id, &peers[2].id);
        }
        assert!(net.run_until(1200, |net| {
            let mut logs = peers.iter().map(|peer| {
                net.app(&peer.id)
                    .expect("app")
                    .world()
                    .resource::<replica_sync::OpLog<u32>>()
                    .snapshot()
            });
            let Some(first) = logs.next() else {
                return false;
            };
            first.len() == 21 && logs.all(|log| log == first)
        }));
        assert_eq!(head_hash_of(&net, &peers[2].id), majority_hash);
    }

    #[test]
    fn eight_peers_author_two_actions_each_and_converge() {
        let Some(testing::SimLogPlayers {
            mut net,
            peers,
            keypairs: _keypairs,
            zone: _zone,
        }) = testing::sim_log_players::<u32>(8)
        else {
            panic!("sim_log_players setup failed");
        };
        let started = Instant::now();
        for round in 0..2_u32 {
            for (peer_index, peer) in peers.iter().enumerate() {
                let action = round * 100 + u32::try_from(peer_index).unwrap_or_default();
                let entry = {
                    let mut log = net
                        .app_mut(&peer.id)
                        .expect("app")
                        .world_mut()
                        .resource_mut::<replica_sync::OpLog<u32>>();
                    log.author(&peer.id, action)
                };
                net.app_mut(&peer.id)
                    .expect("app")
                    .world_mut()
                    .resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<u32>>>()
                    .send(entry);
            }
            net.step();
        }
        let converged = net.run_until(800, |net| {
            let mut logs = peers.iter().map(|peer| {
                net.app(&peer.id)
                    .expect("app")
                    .world()
                    .resource::<replica_sync::OpLog<u32>>()
                    .snapshot()
            });
            let Some(first) = logs.next() else {
                return false;
            };
            first.len() == 16 && logs.all(|log| log == first)
        });
        let elapsed = started.elapsed();
        eprintln!("8 peers x 2 actions convergence wall time: {elapsed:?}");
        assert!(
            converged,
            "8 peers did not converge to identical 16-entry log"
        );
        assert!(
            elapsed.as_secs() < 3,
            "convergence exceeded 3s: {elapsed:?}"
        );
    }
}
