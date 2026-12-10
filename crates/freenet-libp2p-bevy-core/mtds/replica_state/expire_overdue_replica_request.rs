use crate::replica_sync;

pub fn expire_overdue_replica_request<Op>(
    state: &mut replica_sync::state_machine::ReplicaState<Op>,
    now: replica_sync::ElapsedSinceAppStart,
) -> Vec<replica_sync::state_machine::Output<Op>> {
    let Some(at) = state.member_snapshot.requested_at else {
        return Vec::new();
    };
    if (*now).saturating_sub(*at) < replica_sync::REPLICA_REPLY_TIMEOUT {
        return Vec::new();
    }
    state.member_snapshot.requested_at = None;
    tracing::debug!(target: "replica_sync", "replica request expired");
    state.retry_fetch()
}

#[cfg(test)]
mod tests {
    use super::expire_overdue_replica_request;
    use crate::p2p;
    use crate::replica_sync;
    use crate::replica_sync::state_machine::{Input, Output, ReplicaState};
    use crate::testing;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = ReplicaState::<u8>::default();
        let now = replica_sync::ElapsedSinceAppStart::default();
        assert_eq!(expire_overdue_replica_request(&mut state, now), Vec::new());
    }

    #[test]
    fn an_overdue_replica_request_is_retried() {
        let mut state = ReplicaState::<u8>::default();
        let zone = vocabulary::ZoneName::from("r");
        let first = vocabulary::PeerId::from("a");
        let second = vocabulary::PeerId::from("b");
        let joined = state.update(
            Input::Joined {
                zone: zone.clone(),
                prefix: p2p::HistoryKeyPrefix::from("prefix"),
                members: vec![first.clone(), second.clone()],
                liveness: testing::alive_zone_liveness(),
            },
            testing::at_secs(0),
        );
        assert_eq!(
            joined,
            vec![Output::FetchReplicaFromZoneMember {
                peer: first,
                zone: zone.clone(),
            }]
        );
        let outputs = state.update(testing::other_zone_remote_input(1u8), testing::at_secs(31));
        assert_eq!(
            outputs,
            vec![Output::FetchReplicaFromZoneMember { peer: second, zone }]
        );
        assert_eq!(
            state.member_snapshot.requested_at,
            Some(testing::at_secs(31))
        );
    }

    #[test]
    fn a_fresh_replica_request_is_left_alone() {
        let mut state = ReplicaState::<u8>::default();
        let zone = vocabulary::ZoneName::from("r");
        state.update(
            Input::Joined {
                zone,
                prefix: p2p::HistoryKeyPrefix::from("prefix"),
                members: vec![vocabulary::PeerId::from("a"), vocabulary::PeerId::from("b")],
                liveness: testing::alive_zone_liveness(),
            },
            testing::at_secs(0),
        );
        let outputs = state.update(testing::other_zone_remote_input(1u8), testing::at_secs(5));
        assert_eq!(outputs, Vec::new());
        assert_eq!(
            state.member_snapshot.requested_at,
            Some(testing::at_secs(0))
        );
    }
}
