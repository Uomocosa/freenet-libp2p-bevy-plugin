use crate::replica_sync;

pub const fn handle_snapshot_missing<Op>(
    state: &mut replica_sync::state_machine::ReplicaState<Op>,
) -> Vec<replica_sync::state_machine::Output<Op>> {
    state.member_snapshot.requested_at = None;
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::handle_snapshot_missing;
    use crate::replica_sync;
    use crate::replica_sync::state_machine::{Input, Output, Phase, ReplicaState};
    use vocabulary;
    use vocabulary::ZoneLiveness;

    #[test]
    fn test_usage() {
        let mut state = ReplicaState::<u8>::default();
        assert_eq!(handle_snapshot_missing(&mut state), Vec::new());
    }

    #[test]
    fn missing_replica_moves_the_fetch_to_the_next_member() {
        let mut state = ReplicaState::<u8>::default();
        let zone = vocabulary::ZoneName::from("r");
        let first = vocabulary::PeerId::from("a");
        let second = vocabulary::PeerId::from("b");
        let now = replica_sync::ElapsedSinceAppStart::default();
        state.update(
            Input::Joined {
                zone: zone.clone(),
                prefix: vocabulary::HistoryKeyPrefix::from("prefix"),
                members: vec![first, second.clone()],
                liveness: ZoneLiveness::default(),
            },
            now,
        );
        let outputs = state.update(Input::SnapshotMissingFromZoneMember, now);
        assert_eq!(
            outputs,
            vec![Output::FetchReplicaFromZoneMember { peer: second, zone }]
        );
        assert_eq!(state.phase, Phase::FetchingSnapshotFromZoneMember);
    }
}
