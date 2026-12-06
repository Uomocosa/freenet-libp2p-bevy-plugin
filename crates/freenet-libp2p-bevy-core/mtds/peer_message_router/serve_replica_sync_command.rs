use crate::identity;
use crate::p2p;
use crate::testing;

pub fn serve_replica_sync_command(
    router: &mut testing::PeerMessageRouter,
    from: &identity::PeerId,
    command: p2p::Libp2pCommand,
) -> Vec<testing::RoutedEvent> {
    match command {
        p2p::Libp2pCommand::FetchSnapshot {
            peer_id,
            zone,
            part,
        } => {
            let id = router.claim_reply_id(from);
            if router.is_connected(from, &peer_id) {
                vec![testing::RoutedEvent {
                    to: peer_id,
                    event: p2p::Libp2pEvent::ReplicaRequest {
                        id,
                        from: from.clone(),
                        zone,
                        part,
                    },
                }]
            } else {
                vec![testing::RoutedEvent {
                    to: from.clone(),
                    event: p2p::Libp2pEvent::ReplicaSyncRequestFailed {
                        from: peer_id,
                        request: p2p::ReplicaRequest::Replica { zone, page: part },
                    },
                }]
            }
        }
        p2p::Libp2pCommand::FetchReplicaSlice {
            peer_id,
            zone,
            index,
        } => {
            let id = router.claim_reply_id(from);
            if router.is_connected(from, &peer_id) {
                vec![testing::RoutedEvent {
                    to: peer_id,
                    event: p2p::Libp2pEvent::ReplicaSliceRequest {
                        id,
                        from: from.clone(),
                        zone,
                        index,
                    },
                }]
            } else {
                vec![testing::RoutedEvent {
                    to: from.clone(),
                    event: p2p::Libp2pEvent::ReplicaSyncRequestFailed {
                        from: peer_id,
                        request: p2p::ReplicaRequest::Slice { zone, index },
                    },
                }]
            }
        }
        p2p::Libp2pCommand::RespondSnapshot { id, frame } => {
            let Some(requester) = router.pending_snapshot_replies.remove(&id) else {
                return Vec::new();
            };
            let event = match frame {
                p2p::ReplicaResponse::Replica {
                    zone,
                    page,
                    total,
                    data,
                } => p2p::Libp2pEvent::SnapshotPart {
                    from: from.clone(),
                    zone,
                    part: page,
                    total,
                    data,
                },
                p2p::ReplicaResponse::Missing { zone } => p2p::Libp2pEvent::SnapshotMissing {
                    from: from.clone(),
                    zone,
                },
                p2p::ReplicaResponse::Slice { zone, index, data } => {
                    p2p::Libp2pEvent::ReplicaSlice {
                        from: from.clone(),
                        zone,
                        index,
                        data,
                    }
                }
            };
            vec![testing::RoutedEvent {
                to: requester,
                event,
            }]
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::serve_replica_sync_command;
    use crate::identity;
    use crate::p2p;
    use crate::replica_sync;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut router = testing::PeerMessageRouter::new(identity::GameId::from("game"));
        let from = identity::PeerId::from("a");
        let command = p2p::Libp2pCommand::FetchReplicaSlice {
            peer_id: identity::PeerId::from("ghost"),
            zone: identity::ZoneName::from("zone-1"),
            index: replica_sync::ReplicaSliceIndex(1),
        };
        let events = serve_replica_sync_command(&mut router, &from, command);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].to, from);
        assert_eq!(
            events[0].event,
            p2p::Libp2pEvent::ReplicaSyncRequestFailed {
                from: identity::PeerId::from("ghost"),
                request: p2p::ReplicaRequest::Slice {
                    zone: identity::ZoneName::from("zone-1"),
                    index: replica_sync::ReplicaSliceIndex(1),
                },
            }
        );
    }
}
