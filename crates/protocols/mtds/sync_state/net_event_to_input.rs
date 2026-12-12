use crate::replica_sync;
use vocabulary;

pub fn net_event_to_input<Replica: replica_sync::traits::ReplicatedState>(
    event: &vocabulary::NetEvent,
    state: &replica_sync::bevy_systems::SyncState<Replica::Op>,
    clock: &mut replica_sync::LamportClock,
    game: &vocabulary::GameId,
    replica: &Replica,
) -> Option<replica_sync::state_machine::Input<Replica::Op>> {
    match event {
        vocabulary::NetEvent::Gossip { topic, from, data } => {
            let expected = state
                .zone
                .as_ref()
                .map(|zone| vocabulary::Topic::from_replica_sync(game, zone));
            if expected.as_ref() != Some(topic) {
                return None;
            }
            let message =
                bincode::deserialize::<replica_sync::ReplicaSyncTopicMessage<Replica::Op>>(data)
                    .ok()?;
            replica_sync::bevy_systems::SyncState::<Replica::Op>::topic_message_to_input(
                message, from, clock, replica,
            )
        }
        vocabulary::NetEvent::Replica { zone, data, .. } => Some(
            replica_sync::state_machine::Input::ReplicaReceivedFromZoneMember {
                zone: zone.clone(),
                data: data.clone(),
            },
        ),
        vocabulary::NetEvent::SnapshotMissing { .. } => {
            Some(replica_sync::state_machine::Input::SnapshotMissingFromZoneMember)
        }
        vocabulary::NetEvent::ReplicaSyncRequestFailed { from, request } => match request {
            vocabulary::ReplicaRequest::Replica { .. } => Some(
                replica_sync::state_machine::Input::RequestToZoneMemberFailed {
                    from: from.clone(),
                },
            ),
            vocabulary::ReplicaRequest::Slice { index, .. } => Some(
                replica_sync::state_machine::Input::ReplicaSliceRequestFailed {
                    from: from.clone(),
                    index: *index,
                },
            ),
        },
        vocabulary::NetEvent::HistoryRecordFound { id, value } => {
            Some(replica_sync::state_machine::Input::HistoryRecordFound {
                id: id.clone(),
                value: value.clone(),
            })
        }
        vocabulary::NetEvent::HistoryRecordNotFound { id } => {
            Some(replica_sync::state_machine::Input::HistoryRecordNotFound { id: id.clone() })
        }
        vocabulary::NetEvent::ReplicaSliceRequest {
            id, zone, index, ..
        } => Some(replica_sync::state_machine::Input::ReplicaSliceRequested {
            id: *id,
            zone: zone.clone(),
            index: *index,
        }),
        vocabulary::NetEvent::ReplicaSlice {
            from,
            zone,
            index,
            data,
        } => {
            tracing::debug!(target: "replica_sync", "anti-entropy slice from={from} index={} bytes={}", **index, data.len());
            Some(replica_sync::state_machine::Input::ReplicaSliceReceived {
                from: from.clone(),
                zone: zone.clone(),
                index: *index,
                data: data.clone(),
            })
        }
        vocabulary::NetEvent::ReplicaRequest { id, zone, .. } => Some(
            replica_sync::state_machine::Input::ReplicaRequestedByZoneMember {
                id: *id,
                zone: zone.clone(),
            },
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::net_event_to_input;
    use crate::replica_sync;
    use crate::testing;
    use vocabulary;

    #[test]
    fn test_usage() {
        let zone = vocabulary::ZoneName::from("zone");
        let state = replica_sync::bevy_systems::SyncState::<u32>(
            replica_sync::state_machine::ReplicaState {
                zone: Some(zone.clone()),
                ..Default::default()
            },
        );
        let mut clock = replica_sync::LamportClock::default();
        let game = vocabulary::GameId::from("game");
        let replica = testing::FakeReplica::<u32, u32>::default();
        let missing = vocabulary::NetEvent::SnapshotMissing {
            from: vocabulary::PeerId::from("peer"),
            zone,
        };
        assert!(matches!(
            net_event_to_input(&missing, &state, &mut clock, &game, &replica),
            Some(replica_sync::state_machine::Input::SnapshotMissingFromZoneMember)
        ));
        let unrelated = vocabulary::NetEvent::HistoryRecordNotFound {
            id: vocabulary::ZoneHistoryRecordKind::Manifest(vocabulary::HistoryKeyPrefix::from(
                "prefix",
            )),
        };
        assert!(net_event_to_input(&unrelated, &state, &mut clock, &game, &replica).is_some());
    }
}
