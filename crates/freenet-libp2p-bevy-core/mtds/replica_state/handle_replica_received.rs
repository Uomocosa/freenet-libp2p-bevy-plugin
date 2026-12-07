use crate::identity;
use crate::replica_sync;

pub fn handle_replica_received<Op>(
    state: &mut replica_sync::state_machine::ReplicaState<Op>,
    zone: &identity::ZoneName,
    data: Vec<u8>,
) -> Vec<replica_sync::state_machine::Output<Op>> {
    tracing::debug!(target: "replica_sync", "replica received zone={:?} phase={:?}", zone, state.phase);
    if state.phase != replica_sync::state_machine::Phase::FetchingSnapshotFromZoneMember
        || state.zone.as_ref() != Some(zone)
    {
        return Vec::new();
    }
    state.member_snapshot.requested_at = None;
    state.phase = replica_sync::state_machine::Phase::Ready;
    let mut outputs = vec![replica_sync::state_machine::Output::Merge { bytes: data }];
    for (meta, op) in state.buffered_ops.drain(..) {
        outputs.push(replica_sync::state_machine::Output::Apply { meta, op });
    }
    outputs
}

#[cfg(test)]
mod tests {
    use super::handle_replica_received;
    use crate::identity;
    use crate::replica_sync::state_machine::ReplicaState;

    #[test]
    fn test_usage() {
        let mut state = ReplicaState::<u8>::default();
        let outputs =
            handle_replica_received(&mut state, &identity::ZoneName::from("zone"), vec![1, 2, 3]);
        assert_eq!(outputs, Vec::new());
    }
}
