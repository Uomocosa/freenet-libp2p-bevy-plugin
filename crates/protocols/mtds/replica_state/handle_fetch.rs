use crate::replica_sync;
use vocabulary;

#[must_use]
pub fn handle_fetch<Op>(
    state: &replica_sync::state_machine::ReplicaState<Op>,
    id: vocabulary::ReplyId,
    zone: vocabulary::ZoneName,
) -> Vec<replica_sync::state_machine::Output<Op>> {
    tracing::debug!(target: "replica_sync", "replica fetch requested zone={:?}", zone);
    if state.zone.is_none() {
        return Vec::new();
    }
    vec![replica_sync::state_machine::Output::SendReplicaToZoneMember { id, zone }]
}

#[cfg(test)]
mod tests {
    use super::handle_fetch;
    use crate::replica_sync::state_machine::ReplicaState;
    use vocabulary;

    #[test]
    fn test_usage() {
        let state = ReplicaState::<u8>::default();
        let outputs = handle_fetch(
            &state,
            vocabulary::ReplyId(1),
            vocabulary::ZoneName::from("zone"),
        );
        assert_eq!(outputs, Vec::new());
    }
}
