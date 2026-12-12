use crate::replica_sync;
use vocabulary;

pub fn handle_history_record_not_found<Op>(
    state: &mut replica_sync::state_machine::ReplicaState<Op>,
    id: &vocabulary::ZoneHistoryRecordKind,
) -> Vec<replica_sync::state_machine::Output<Op>> {
    let prefix = id.record_prefix().clone();
    if state
        .kademlia_history
        .pending_fetch
        .as_ref()
        .map(|pending| &pending.prefix)
        != Some(&prefix)
    {
        return Vec::new();
    }
    state.kademlia_history.pending_fetch = None;
    match state.phase {
        replica_sync::state_machine::Phase::Ready => {
            vec![replica_sync::state_machine::Output::MergeAndWriteHistory {
                prefix,
                stored_manifest: None,
                stored_snapshot: None,
            }]
        }
        replica_sync::state_machine::Phase::FetchingHistoryFromKademlia => {
            let Some(zone) = state.zone.clone() else {
                return Vec::new();
            };
            let liveness = state.kademlia_history.liveness;
            if !liveness.is_zone_still_listed {
                state.phase = replica_sync::state_machine::Phase::Failed;
                return vec![replica_sync::state_machine::Output::ZoneGone { zone }];
            }
            if !liveness.has_other_history_holders && state.kademlia_history.fetch_retries == 0 {
                state.phase = replica_sync::state_machine::Phase::Ready;
                let mut outputs = Vec::new();
                for (meta, op) in state.buffered_ops.drain(..) {
                    outputs.push(replica_sync::state_machine::Output::Apply { meta, op });
                }
                return outputs;
            }
            if state.kademlia_history.fetch_retries < state.kademlia_history.max_fetch_retries {
                state.kademlia_history.fetch_retries =
                    state.kademlia_history.fetch_retries.saturating_add(1);
                return state.start_kademlia_history_fetch();
            }
            state.phase = replica_sync::state_machine::Phase::Failed;
            vec![replica_sync::state_machine::Output::HistoryUnavailable { zone }]
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::handle_history_record_not_found;
    use crate::replica_sync::state_machine::{Output, PendingHistoryFetch, Phase, ReplicaState};
    use vocabulary;
    use vocabulary::ZoneLiveness;

    #[test]
    fn test_usage() {
        let mut state = ReplicaState::<u8>::default();
        let zone = vocabulary::ZoneName::from("r");
        let prefix = vocabulary::HistoryKeyPrefix::from("abc");
        state.zone = Some(zone.clone());
        state.phase = Phase::FetchingHistoryFromKademlia;
        state.kademlia_history.is_enabled = true;
        state.kademlia_history.prefix = Some(prefix.clone());
        state.kademlia_history.liveness = ZoneLiveness {
            is_zone_still_listed: false,
            has_other_history_holders: false,
        };
        state.kademlia_history.pending_fetch = Some(PendingHistoryFetch {
            prefix: prefix.clone(),
            manifest: None,
            received_chunks: BTreeMap::new(),
            records_requested_at: None,
        });
        let outputs = handle_history_record_not_found(
            &mut state,
            &vocabulary::ZoneHistoryRecordKind::Manifest(prefix),
        );
        assert_eq!(state.phase, Phase::Failed);
        assert_eq!(outputs, vec![Output::ZoneGone { zone }]);
    }
}
