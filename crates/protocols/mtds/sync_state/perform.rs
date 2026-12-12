use std::time::Duration;

use bevy::prelude::MessageWriter;
use tracing::{debug, warn};

use crate::replica_sync;
use crate::replica_sync::traits::HistoryRecordWrites;
use vocabulary;

pub fn perform<Replica: replica_sync::traits::ReplicatedState>(
    output: replica_sync::state_machine::Output<Replica::Op>,
    zone: &mut Replica,
    clock: replica_sync::LamportClock,
    per_zone_bytes: vocabulary::HistoryByteCount,
    record_ttl: Duration,
    pending: &mut Vec<vocabulary::NetCommand>,
    failures: &mut Option<MessageWriter<replica_sync::JoinFailure>>,
    game: &vocabulary::GameId,
) {
    use replica_sync::state_machine::Output;
    use vocabulary::NetCommand;
    match output {
        Output::FetchReplicaFromZoneMember { peer, zone } => {
            pending.push(NetCommand::FetchReplica {
                peer_id: peer,
                zone,
            });
        }
        Output::SendReplicaToZoneMember { id, zone: name } => {
            let frame =
                replica_sync::bevy_systems::SyncState::<Replica::Op>::replica_frame(zone, name);
            pending.push(NetCommand::RespondReplicaRequest {
                id,
                response: frame,
            });
        }
        Output::Merge { bytes } => match bincode::deserialize::<Replica::Snapshot>(&bytes) {
            Ok(snapshot) => zone.merge(snapshot),
            Err(error) => warn!(target: "replica_sync", error = %error, "merge decode failed"),
        },
        Output::Apply { meta, op } => zone.apply(meta, &op),
        Output::GetHistoryRecord { id } => pending.push(NetCommand::GetHistoryRecord { id }),
        Output::MergeAndWriteHistory {
            prefix,
            stored_manifest,
            stored_snapshot,
        } => {
            pending.extend(zone.merge_and_write_history_records(
                &prefix,
                stored_manifest.as_ref(),
                stored_snapshot.as_deref(),
                u64::from(*clock),
                per_zone_bytes,
                record_ttl,
            ));
        }
        Output::ZoneGone { zone } => {
            if let Some(writer) = failures {
                writer.write(replica_sync::JoinFailure::ZoneGone(zone));
            }
        }
        Output::HistoryUnavailable { zone } => {
            if let Some(writer) = failures {
                writer.write(replica_sync::JoinFailure::HistoryUnavailable(zone));
            }
        }
        Output::PublishSliceContentHashes { zone, hashes } => {
            let slices = hashes.len();
            debug!(target: "replica_sync", zone = %zone, slices, "anti-entropy publish");
            let msg =
                replica_sync::ReplicaSyncTopicMessage::<Replica::Op>::CompareSliceContentHashes {
                    zone: zone.clone(),
                    hashes,
                };
            let data = match bincode::serialize(&msg) {
                Ok(data) => data,
                Err(error) => {
                    warn!(target: "replica_sync", error = %error, "publish encode failed");
                    return;
                }
            };
            pending.push(NetCommand::Publish {
                topic: vocabulary::Topic::from_replica_sync(game, &zone),
                data,
            });
        }
        Output::FetchReplicaSlice { peer, zone, index } => {
            pending.push(NetCommand::FetchReplicaSlice {
                peer_id: peer,
                zone,
                index,
            });
        }
        Output::SendReplicaSlice {
            id,
            zone: name,
            index,
        } => {
            let frame = bincode::serialize(&zone.slice_snapshot(index)).map_or_else(
                |error| {
                    warn!(target: "replica_sync", error = %error, "slice encode failed");
                    vocabulary::ReplicaResponse::Missing { zone: name.clone() }
                },
                |data| vocabulary::ReplicaResponse::Slice {
                    zone: name.clone(),
                    index,
                    data,
                },
            );
            pending.push(NetCommand::RespondReplicaRequest {
                id,
                response: frame,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::perform;
    use crate::replica_sync;
    use crate::replica_sync::traits::ReplicatedState;
    use crate::testing;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut zone = testing::FakeReplica::<u8, Vec<u8>>::default();
        let mut pending = Vec::new();
        let game = vocabulary::GameId::from("game");
        perform(
            replica_sync::state_machine::Output::GetHistoryRecord {
                id: vocabulary::ZoneHistoryRecordKind::Manifest(
                    vocabulary::HistoryKeyPrefix::from("abc"),
                ),
            },
            &mut zone,
            replica_sync::LamportClock::default(),
            vocabulary::HistoryByteCount::from(1_u64),
            std::time::Duration::from_secs(1),
            &mut pending,
            &mut None,
            &game,
        );
        assert_eq!(pending.len(), 1);
    }

    #[test]
    fn replica_frame_serializes_the_whole_replica() {
        let zone = testing::FakeReplica::<u8, Vec<u8>> {
            stored_snapshot: vec![1, 2, 3],
            ..Default::default()
        };
        let name = vocabulary::ZoneName::from("zone");
        let expected = bincode::serialize(&zone.snapshot()).expect("snapshot");
        let frame = replica_sync::bevy_systems::SyncState::<u8>::replica_frame(&zone, name);
        assert_eq!(
            frame,
            vocabulary::ReplicaResponse::Replica {
                zone: vocabulary::ZoneName::from("zone"),
                data: expected,
            }
        );
    }
}
