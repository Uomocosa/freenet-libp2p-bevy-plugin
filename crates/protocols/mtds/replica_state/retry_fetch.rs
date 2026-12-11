use crate::replica_sync;

pub fn retry_fetch<Op>(
    state: &mut replica_sync::state_machine::ReplicaState<Op>,
) -> Vec<replica_sync::state_machine::Output<Op>> {
    if state.phase != replica_sync::state_machine::Phase::FetchingSnapshotFromZoneMember {
        return Vec::new();
    }
    let next = state.fetch_next();
    if !next.is_empty() {
        return next;
    }
    state.finish_member_fetch()
}

#[cfg(test)]
mod tests {
    use super::retry_fetch;
    use crate::replica_sync::state_machine::ReplicaState;

    #[test]
    fn test_usage() {
        let mut state = ReplicaState::<u8>::default();
        assert_eq!(retry_fetch(&mut state), Vec::new());
    }
}
