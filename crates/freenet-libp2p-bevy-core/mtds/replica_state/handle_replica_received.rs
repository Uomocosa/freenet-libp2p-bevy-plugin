use crate::replica_sync;
use vocabulary;

pub fn handle_replica_received<Op>(
    state: &mut replica_sync::state_machine::ReplicaState<Op>,
    zone: &vocabulary::ZoneName,
    data: Vec<u8>,
) -> Vec<replica_sync::state_machine::Output<Op>> {
    tracing::debug!(
        target: "replica_sync",
        zone = %zone.as_str(),
        phase = ?state.phase,
        bytes = data.len(),
        "replica received"
    );
    if state.phase != replica_sync::state_machine::Phase::FetchingSnapshotFromZoneMember
        || state.zone.as_ref() != Some(zone)
    {
        tracing::debug!(
            target: "replica_sync",
            zone = %zone.as_str(),
            phase = ?state.phase,
            expected_zone = ?state.zone,
            "replica ignored"
        );
        return Vec::new();
    }
    state.member_snapshot.requested_at = None;
    state.phase = replica_sync::state_machine::Phase::Ready;
    tracing::info!(target: "replica_sync", zone = %zone.as_str(), "replica applied: phase ready");
    let mut outputs = vec![replica_sync::state_machine::Output::Merge { bytes: data }];
    for (meta, op) in state.buffered_ops.drain(..) {
        outputs.push(replica_sync::state_machine::Output::Apply { meta, op });
    }
    outputs
}

#[cfg(test)]
mod tests {
    use super::handle_replica_received;
    use crate::replica_sync::state_machine::ReplicaState;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = ReplicaState::<u8>::default();
        let outputs = handle_replica_received(
            &mut state,
            &vocabulary::ZoneName::from("zone"),
            vec![1, 2, 3],
        );
        assert_eq!(outputs, Vec::new());
    }
}
