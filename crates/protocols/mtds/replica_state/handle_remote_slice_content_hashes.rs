use crate::replica_sync;
use vocabulary;

pub fn handle_remote_slice_content_hashes<Op>(
    state: &replica_sync::state_machine::ReplicaState<Op>,
    from: &vocabulary::PeerId,
    local: &replica_sync::ReplicaSliceContentHashes,
    remote: &replica_sync::ReplicaSliceContentHashes,
) -> Vec<replica_sync::state_machine::Output<Op>> {
    if state.phase != replica_sync::state_machine::Phase::Ready {
        tracing::debug!(
            target: "replica_sync",
            from = %from,
            phase = ?state.phase,
            reason = "remote-hashes-not-ready",
            "anti-entropy ignored"
        );
        return Vec::new();
    }
    let Some(zone) = state.zone.clone() else {
        tracing::debug!(
            target: "replica_sync",
            from = %from,
            phase = ?state.phase,
            reason = "remote-hashes-no-zone",
            "anti-entropy ignored"
        );
        return Vec::new();
    };
    let max_fetches = state.slice_anti_entropy.max_fetches_per_peer;
    let awaiting_len = state
        .slice_anti_entropy
        .fetches_awaiting_reply
        .get(from)
        .map_or(0, std::collections::BTreeMap::len);
    let outputs: Vec<replica_sync::state_machine::Output<Op>> =
        replica_sync::state_machine::ReplicaState::<Op>::mismatched_slices(local, remote)
            .into_iter()
            .filter(|index| {
                !state
                    .slice_anti_entropy
                    .fetches_awaiting_reply
                    .get(from)
                    .is_some_and(|awaiting| awaiting.contains_key(index))
            })
            .take(max_fetches.saturating_sub(awaiting_len))
            .map(
                |index| replica_sync::state_machine::Output::FetchReplicaSlice {
                    peer: from.clone(),
                    zone: zone.clone(),
                    index,
                },
            )
            .collect();
    tracing::debug!(
        target: "replica_sync",
        from = %from,
        zone = %zone.as_str(),
        fetches = outputs.len(),
        max_fetches,
        awaiting = awaiting_len,
        "anti-entropy compare"
    );
    outputs
}

#[cfg(test)]
mod tests {
    use super::handle_remote_slice_content_hashes;
    use crate::replica_sync;
    use crate::replica_sync::state_machine::ReplicaState;
    use vocabulary;

    #[test]
    fn test_usage() {
        let state = ReplicaState::<u8>::default();
        let local = replica_sync::ReplicaSliceContentHashes::default();
        let outputs = handle_remote_slice_content_hashes(
            &state,
            &vocabulary::PeerId::from("peer"),
            &local,
            &local,
        );
        assert_eq!(outputs, Vec::new());
    }
}
