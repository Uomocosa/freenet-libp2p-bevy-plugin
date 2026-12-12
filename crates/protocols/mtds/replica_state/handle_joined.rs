use crate::p2p;
use crate::replica_sync;
use vocabulary;

pub fn handle_joined<Op>(
    state: &mut replica_sync::state_machine::ReplicaState<Op>,
    zone: vocabulary::ZoneName,
    prefix: p2p::HistoryKeyPrefix,
    members: Vec<vocabulary::PeerId>,
    liveness: replica_sync::state_machine::ZoneLiveness,
) -> Vec<replica_sync::state_machine::Output<Op>> {
    state.zone = Some(zone);
    state.phase = replica_sync::state_machine::Phase::FetchingSnapshotFromZoneMember;
    state.buffered_ops.clear();
    let mut members = members;
    members.sort();
    state.member_snapshot = replica_sync::state_machine::MemberSnapshotFetchState {
        members,
        asked_members: Vec::new(),
        current_source: None,
        requested_at: None,
    };
    state.slice_anti_entropy.fetches_awaiting_reply.clear();
    state.kademlia_history.prefix = Some(prefix);
    state.kademlia_history.liveness = liveness;
    state.kademlia_history.fetch_retries = 0;
    state.kademlia_history.pending_fetch = None;
    let next = state.fetch_next();
    let is_fetching_snapshot = !next.is_empty();
    tracing::debug!(
        target: "replica_sync",
        zone = ?state.zone,
        members = ?state.member_snapshot.members,
        is_fetching_snapshot,
        history_enabled = state.kademlia_history.is_enabled,
        "snapshot joined"
    );
    if is_fetching_snapshot {
        return next;
    }
    tracing::debug!(
        target: "replica_sync",
        zone = ?state.zone,
        history_enabled = state.kademlia_history.is_enabled,
        "snapshot fetch skipped: no member source"
    );
    state.finish_member_fetch()
}

#[cfg(test)]
mod tests {
    use super::handle_joined;
    use crate::p2p;
    use crate::replica_sync;
    use crate::replica_sync::state_machine::{ReplicaState, ZoneLiveness};
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = ReplicaState::<u8>::default();
        let outputs = handle_joined(
            &mut state,
            vocabulary::ZoneName::from("zone"),
            p2p::HistoryKeyPrefix::from("prefix"),
            vec![vocabulary::PeerId::from("peer")],
            ZoneLiveness::default(),
        );
        assert_eq!(outputs.len(), 1);
        assert_eq!(
            state.phase,
            replica_sync::state_machine::Phase::FetchingSnapshotFromZoneMember
        );
    }

    #[test]
    fn a_lone_zone_creator_without_history_becomes_ready() {
        let mut state = ReplicaState::<u8>::default();
        let zone = vocabulary::ZoneName::from("zone");
        let outputs = handle_joined(
            &mut state,
            zone.clone(),
            p2p::HistoryKeyPrefix::from("prefix"),
            Vec::new(),
            ZoneLiveness::default(),
        );
        assert_eq!(outputs, Vec::new());
        assert_eq!(state.phase, replica_sync::state_machine::Phase::Ready);
        let meta = replica_sync::OpMeta {
            lamport: 1,
            author: vocabulary::Author(2),
        };
        let outputs = state.handle_remote(&zone, meta, 7_u8);
        assert_eq!(
            outputs,
            vec![replica_sync::state_machine::Output::Apply { meta, op: 7_u8 }]
        );
    }
}
