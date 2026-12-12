use crate::replica_sync;
use vocabulary;

#[must_use]
pub fn handle_replica_slice_requested<Op>(
    state: &replica_sync::state_machine::ReplicaState<Op>,
    id: vocabulary::ReplyId,
    zone: vocabulary::ZoneName,
    index: vocabulary::ReplicaSliceIndex,
) -> Vec<replica_sync::state_machine::Output<Op>> {
    if state.zone.as_ref() != Some(&zone) {
        return Vec::new();
    }
    vec![replica_sync::state_machine::Output::SendReplicaSlice { id, zone, index }]
}

#[cfg(test)]
mod tests {
    use super::handle_replica_slice_requested;
    use crate::replica_sync::state_machine::ReplicaState;
    use vocabulary;

    #[test]
    fn test_usage() {
        let state = ReplicaState::<u8>::default();
        let outputs = handle_replica_slice_requested(
            &state,
            vocabulary::ReplyId(1),
            vocabulary::ZoneName::from("zone"),
            vocabulary::ReplicaSliceIndex(0),
        );
        assert_eq!(outputs, Vec::new());
    }
}
