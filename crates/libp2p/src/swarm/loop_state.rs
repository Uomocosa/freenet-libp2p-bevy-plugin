use std::collections::BTreeMap;
use std::time::Duration;

use libp2p::gossipsub;
use libp2p::kad;
use libp2p::request_response;
use libp2p::swarm::SwarmEvent;
use libp2p::swarm::dial_opts::PeerCondition;

use atomic_delegate_macros::atomic_delegates;

use crate::plugin;
use crate::swarm;
#[cfg(feature = "testing")]
use crate::testing;
use leyline_protocols::p2p;
use vocabulary;

pub struct LoopState<Payload: vocabulary::GamePayload> {
    pub(crate) swarm: libp2p::Swarm<swarm::Behaviour<Payload>>,
    pub(crate) event_tx: tokio::sync::mpsc::UnboundedSender<vocabulary::Incoming<Payload>>,
    pub(crate) subscriptions: p2p::ZoneSubscriptions,
    pub(crate) held_topics: p2p::HeldTopics,
    pub(crate) snapshot_replies: swarm::swarm_loop::PendingSnapshotReplies,
    pub(crate) outbound_replica_pages: swarm::swarm_loop::OutboundReplicaPages,
    pub(crate) inbound_replica_pages: std::collections::HashMap<
        (vocabulary::PeerId, vocabulary::ZoneName),
        swarm::swarm_loop::ReplicaPages,
    >,
    pub(crate) replica_sync_requests_in_flight:
        BTreeMap<request_response::OutboundRequestId, swarm::ReplicaWireRequest>,
    pub(crate) listen_addrs: Vec<vocabulary::PeerAddr>,
    pub(crate) ready_deadline: Option<tokio::time::Instant>,
    pub(crate) ready_debounce: Duration,
    pub(crate) mode: plugin::TransportMode,
}

impl<Payload: vocabulary::GamePayload> LoopState<Payload> {
    #[must_use]
    pub fn new(
        swarm: libp2p::Swarm<swarm::Behaviour<Payload>>,
        event_tx: tokio::sync::mpsc::UnboundedSender<vocabulary::Incoming<Payload>>,
        subscriptions: p2p::ZoneSubscriptions,
        snapshot_replies: swarm::swarm_loop::PendingSnapshotReplies,
        ready_debounce: Duration,
        mode: plugin::TransportMode,
    ) -> Self {
        Self {
            swarm,
            event_tx,
            subscriptions,
            held_topics: p2p::HeldTopics::default(),
            snapshot_replies,
            outbound_replica_pages: swarm::swarm_loop::OutboundReplicaPages::default(),
            inbound_replica_pages: std::collections::HashMap::new(),
            replica_sync_requests_in_flight: BTreeMap::new(),
            listen_addrs: Vec::new(),
            ready_deadline: None,
            ready_debounce,
            mode,
        }
    }
}

#[atomic_delegates]
impl<Payload: vocabulary::GamePayload> LoopState<Payload> {
    pub fn dial_peer(
        &mut self,
        peer_id: &vocabulary::PeerId,
        addrs: &[vocabulary::PeerAddr],
        condition: PeerCondition,
    ) {
    }
    pub fn dispatch_command(
        &mut self,
        config: &plugin::GossipsubConfig,
        cmd: Option<vocabulary::Outgoing<Payload>>,
    ) -> bool {
    }
    pub fn handle_kademlia_query_result(&self, result: kad::QueryResult) {}
    pub fn log_mesh_snapshot(&self) {}
    pub fn measure_history_store(
        &mut self,
    ) -> BTreeMap<vocabulary::HistoryKeyPrefix, vocabulary::HistoryByteCount> {
    }
    pub fn publish_zone(
        &mut self,
        config: &plugin::GossipsubConfig,
        zone: &vocabulary::ZoneName,
        payload: &Payload,
    ) {
    }
    pub fn put_history_record(
        &mut self,
        id: &vocabulary::ZoneHistoryRecordKind,
        value: Vec<u8>,
        ttl: Duration,
    ) {
    }
    pub fn remove_history_records(&mut self, prefix: &vocabulary::HistoryKeyPrefix) {}
    pub fn seed_kad_peer(&mut self, peer_id: &vocabulary::PeerId, addrs: &[vocabulary::PeerAddr]) {}
    pub fn send_replica_sync_request(
        &mut self,
        peer_id: &vocabulary::PeerId,
        request: swarm::ReplicaWireRequest,
    ) {
    }
    pub fn subscribe_zone(&mut self, zone: vocabulary::ZoneName) {}
    pub fn unsubscribe_zone(&mut self, zone: &vocabulary::ZoneName) {}
    pub fn watch_zone(&mut self, zone: vocabulary::ZoneName) {}
    pub fn unwatch_zone(&mut self, zone: &vocabulary::ZoneName) {}
    pub fn dial_mdns_peers(&mut self, peers: Vec<(libp2p::PeerId, libp2p::Multiaddr)>) {}
    pub fn dispatch_net_command(&mut self, command: vocabulary::NetCommand) {}
    pub fn subscribe_gossip(&mut self, topic: &vocabulary::Topic) {}
    pub fn unsubscribe_gossip(&mut self, topic: &vocabulary::Topic) {}
    pub fn handle_gossipsub(&mut self, gossip_event: gossipsub::Event) {}
    pub fn handle_message(
        &mut self,
        peer: &libp2p::PeerId,
        message: request_response::Message<Payload, Payload>,
    ) {
    }
    pub fn handle_peer_exchange(
        &mut self,
        peer: &libp2p::PeerId,
        message: request_response::Message<Vec<u8>, Vec<u8>>,
    ) {
    }
    pub fn handle_replica_sync(
        &mut self,
        peer: &libp2p::PeerId,
        message: request_response::Message<swarm::ReplicaWireRequest, swarm::ReplicaWireResponse>,
    ) {
    }
    pub fn handle_replica_page(
        &mut self,
        from: &vocabulary::PeerId,
        request: &swarm::ReplicaWireRequest,
        zone: vocabulary::ZoneName,
        page: u32,
        total: u32,
        data: Vec<u8>,
    ) {
    }
    pub fn handle_swarm_event(
        &mut self,
        event: SwarmEvent<swarm::behaviour::BehaviourEvent<Payload>>,
    ) {
    }
    pub fn note_connection(
        &mut self,
        event: SwarmEvent<swarm::behaviour::BehaviourEvent<Payload>>,
    ) {
    }
}

impl<Payload: vocabulary::GamePayload> LoopState<Payload> {
    pub fn note_dial_failure(
        &mut self,
        peer_id: Option<libp2p::PeerId>,
        error: &libp2p::swarm::DialError,
    ) {
        let Some(peer_id) = peer_id else {
            tracing::debug!(target: "p2p", error = %error, "p2p dial failed without peer");
            return;
        };
        tracing::warn!(target: "p2p", peer = %peer_id, error = %error, "p2p dial failed");
        if self
            .event_tx
            .send(vocabulary::Incoming::Net(
                vocabulary::NetEvent::DialFailed {
                    peer_id: vocabulary::PeerId(peer_id.to_string()),
                    reason: error.to_string(),
                },
            ))
            .is_err()
        {
            tracing::warn!(
                target: "p2p",
                peer = %peer_id,
                dropped = "dial failed",
                "p2p event channel closed"
            );
        }
    }
    pub(crate) fn publish_joined(&mut self, config: &plugin::GossipsubConfig, payload: &Payload) {
        let Some(zone) = self.subscriptions.joined().next().cloned() else {
            tracing::warn!(target: "p2p", "p2p zone publish rejected: no joined zone");
            if self
                .event_tx
                .send(vocabulary::Incoming::Error(
                    "zone publish: no joined zone".to_string(),
                ))
                .is_err()
            {
                tracing::warn!(
                    target: "p2p",
                    dropped = "zone publish error",
                    "p2p event channel closed"
                );
            }
            return;
        };
        self.publish_zone(config, &zone, payload);
    }
    pub(crate) fn log_gossip_in(
        &self,
        propagation_source: &libp2p::PeerId,
        message_id: &libp2p::gossipsub::MessageId,
        message: &gossipsub::Message,
    ) {
        let mesh = self
            .swarm
            .behaviour()
            .gossipsub
            .mesh_peers(&message.topic)
            .count();
        tracing::debug!(
            target: "p2p",
            source = %propagation_source,
            message = %message_id,
            topic = %message.topic,
            mesh,
            "p2p gossip received"
        );
    }
    pub(crate) fn forward_gossip(
        &self,
        propagation_source: libp2p::PeerId,
        message: gossipsub::Message,
    ) {
        let from = vocabulary::PeerId(message.source.unwrap_or(propagation_source).to_string());
        let Some(zone) = self
            .subscriptions
            .zone(&vocabulary::Topic::from(message.topic.as_str()))
        else {
            self.event_tx
                .send(vocabulary::Incoming::Net(vocabulary::NetEvent::Gossip {
                    topic: vocabulary::Topic(message.topic.to_string()),
                    from,
                    data: message.data,
                }))
                .ok();
            return;
        };
        match bincode::deserialize::<Payload>(&message.data) {
            Ok(payload) => {
                self.event_tx
                    .send(vocabulary::Incoming::ZoneMessage {
                        zone: zone.clone(),
                        from,
                        payload,
                    })
                    .ok();
            }
            Err(error) => {
                self.event_tx
                    .send(vocabulary::Incoming::Error(format!(
                        "zone payload decode failed: {error}"
                    )))
                    .ok();
            }
        }
    }
    pub(crate) fn log_closed(
        &self,
        peer_id: &libp2p::PeerId,
        connection_id: libp2p::swarm::ConnectionId,
        endpoint: &libp2p::core::ConnectedPoint,
        remaining: u32,
        cause: Option<&libp2p::swarm::ConnectionError>,
    ) {
        if let Some(reason) = cause {
            tracing::info!(
                target: "p2p",
                peer = %peer_id,
                connection = %connection_id,
                address = %endpoint.get_remote_address(),
                dialer = endpoint.is_dialer(),
                still_connected = self.swarm.is_connected(peer_id),
                remaining,
                reason = %reason,
                "p2p connection closed",
            );
        } else {
            tracing::info!(
                target: "p2p",
                peer = %peer_id,
                connection = %connection_id,
                address = %endpoint.get_remote_address(),
                dialer = endpoint.is_dialer(),
                still_connected = self.swarm.is_connected(peer_id),
                remaining,
                "p2p connection closed",
            );
        }
    }
}

#[atomic_delegates]
impl<Payload: vocabulary::GamePayload> LoopState<Payload> {
    pub(crate) fn history_event(result: kad::QueryResult) -> Option<vocabulary::NetEvent> {}
    pub(crate) fn handle_identify(&self, peer_id: &libp2p::PeerId, info: &libp2p::identify::Info) {}
    pub(crate) fn publish_gossip(&mut self, topic: &vocabulary::Topic, data: Vec<u8>) {}
    pub(crate) fn log_established(
        peer_id: &libp2p::PeerId,
        connection_id: libp2p::swarm::ConnectionId,
        endpoint: &libp2p::core::ConnectedPoint,
    ) {
    }
}

#[cfg(feature = "testing")]
impl<Payload: vocabulary::GamePayload> LoopState<Payload> {
    pub(crate) fn dispatch_test_command(&mut self, command: testing::TestCommand) {
        match command {
            testing::TestCommand::Block(peer_id) => self.block_peer_for_test(&peer_id),
            testing::TestCommand::Unblock(peer_id) => self.unblock_peer_for_test(&peer_id),
        }
    }
    pub(crate) fn block_peer_for_test(&mut self, peer_id: &vocabulary::PeerId) {
        if let Ok(libp2p_peer_id) = peer_id.parse::<libp2p::PeerId>() {
            let _ = (
                self.swarm
                    .behaviour_mut()
                    .block_list
                    .block_peer(libp2p_peer_id),
                self.swarm.disconnect_peer_id(libp2p_peer_id),
            );
        }
    }
    pub(crate) fn unblock_peer_for_test(&mut self, peer_id: &vocabulary::PeerId) {
        let Ok(libp2p_peer_id) = peer_id.parse::<libp2p::PeerId>() else {
            return;
        };
        self.swarm
            .behaviour_mut()
            .block_list
            .unblock_peer(libp2p_peer_id);
        let _ = self.swarm.dial(libp2p_peer_id);
    }
}

#[cfg(test)]
mod tests {

    use crate::plugin;
    use crate::testing;
    use leyline_protocols::p2p;
    use libp2p::gossipsub;
    use libp2p::gossipsub::IdentTopic;
    use libp2p::swarm::DialError;
    use vocabulary;
    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let topic = vocabulary::Topic::from("global/topic");
        state.dispatch_net_command(vocabulary::NetCommand::Subscribe {
            topic: topic.clone(),
        });
        let hash = IdentTopic::new(topic.as_str()).hash();
        assert!(
            state
                .swarm
                .behaviour()
                .gossipsub
                .topics()
                .any(|t| *t == hash)
        );
    }

    #[tokio::test]
    async fn zone_subscribe_and_unsubscribe_track_the_map() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let zone = vocabulary::ZoneName::from("zone-a");
        let topic = state.subscriptions.zone_topic(&zone);
        let hash = gossipsub::IdentTopic::new(topic.as_str()).hash();
        state.dispatch_net_command(vocabulary::NetCommand::SubscribeZone { zone: zone.clone() });
        assert_eq!(state.subscriptions.zone(&topic), Some(&zone));
        assert!(
            state
                .swarm
                .behaviour()
                .gossipsub
                .topics()
                .any(|t| *t == hash)
        );
        state.dispatch_net_command(vocabulary::NetCommand::UnsubscribeZone { zone });
        assert!(state.subscriptions.zone(&topic).is_none());
        assert!(
            !state
                .swarm
                .behaviour()
                .gossipsub
                .topics()
                .any(|t| *t == hash)
        );
    }

    #[tokio::test]
    async fn unsubscribe_leaves_the_swarm_only_after_the_last_hold() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let topic = vocabulary::Topic::from("global/topic");
        let hash = IdentTopic::new(topic.as_str()).hash();
        state.dispatch_net_command(vocabulary::NetCommand::Subscribe {
            topic: topic.clone(),
        });
        state.dispatch_net_command(vocabulary::NetCommand::Subscribe {
            topic: topic.clone(),
        });
        state.dispatch_net_command(vocabulary::NetCommand::Unsubscribe {
            topic: topic.clone(),
        });
        assert!(
            state
                .swarm
                .behaviour()
                .gossipsub
                .topics()
                .any(|t| *t == hash),
            "still subscribed after one of two holds was released"
        );
        state.dispatch_net_command(vocabulary::NetCommand::Unsubscribe { topic });
        assert!(
            !state
                .swarm
                .behaviour()
                .gossipsub
                .topics()
                .any(|t| *t == hash)
        );
    }

    #[test]
    fn test_usage_1() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let relay = libp2p::PeerId::random();
        let event = testing::gossipsub_message_event(
            relay,
            None,
            vec![7],
            gossipsub::TopicHash::from_raw("global/topic"),
        );
        state.handle_gossipsub(event);
        let Ok(vocabulary::Incoming::Net(vocabulary::NetEvent::Gossip { topic, from, data })) =
            rx.try_recv()
        else {
            panic!("expected a gossip event");
        };
        assert_eq!((topic.as_str(), data), ("global/topic", vec![7]));
        assert_eq!(from.as_str(), relay.to_string());
    }

    #[test]
    fn registered_zone_topic_becomes_a_zone_message() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let zone = vocabulary::ZoneName::from("zone-a");
        let topic = state.subscriptions.zone_topic(&zone);
        state
            .subscriptions
            .hold(zone.clone(), p2p::ZoneHolder::Member);
        let data = bincode::serialize(&9u32).unwrap();
        state.handle_gossipsub(testing::gossipsub_message_event(
            libp2p::PeerId::random(),
            Some(libp2p::PeerId::random()),
            data,
            gossipsub::TopicHash::from_raw(topic.as_str()),
        ));
        let Ok(vocabulary::Incoming::ZoneMessage {
            zone: got, payload, ..
        }) = rx.try_recv()
        else {
            panic!("expected a zone message");
        };
        assert_eq!((got, payload), (zone, 9));
    }

    #[test]
    fn undecodable_zone_payload_is_an_error() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let zone = vocabulary::ZoneName::from("zone-a");
        let topic = state.subscriptions.zone_topic(&zone);
        state.subscriptions.hold(zone, p2p::ZoneHolder::Member);
        state.handle_gossipsub(testing::gossipsub_message_event(
            libp2p::PeerId::random(),
            None,
            Vec::new(),
            gossipsub::TopicHash::from_raw(topic.as_str()),
        ));
        let Ok(vocabulary::Incoming::Error(message)) = rx.try_recv() else {
            panic!("expected an error event");
        };
        assert!(message.contains("decode failed"));
    }

    #[test]
    fn test_usage_2() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let peer = libp2p::PeerId::random();
        state.note_dial_failure(Some(peer), &DialError::NoAddresses);
        let Ok(vocabulary::Incoming::Net(vocabulary::NetEvent::DialFailed { peer_id, .. })) =
            rx.try_recv()
        else {
            panic!("expected a dial failure");
        };
        assert_eq!(peer_id.as_str(), peer.to_string());
        state.note_dial_failure(None, &DialError::NoAddresses);
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn test_usage_3() {
        let (state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        assert_eq!(state.mode, plugin::TransportMode::Both);
    }

    #[test]
    fn invalid_fetch_snapshot_sends_replica_sync_failure() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let peer = vocabulary::PeerId::from("not-a-peer-id");
        let zone = vocabulary::ZoneName::from("r");
        state.dispatch_net_command(vocabulary::NetCommand::FetchReplica {
            peer_id: peer.clone(),
            zone: zone.clone(),
        });
        let Ok(vocabulary::Incoming::Net(vocabulary::NetEvent::ReplicaSyncRequestFailed {
            from,
            request,
        })) = rx.try_recv()
        else {
            panic!("expected a zone sync failure");
        };
        assert_eq!(from, peer);
        assert_eq!(request, vocabulary::ReplicaRequest::Replica { zone });
    }

    #[test]
    fn invalid_fetch_slice_sends_replica_sync_failure() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let peer = vocabulary::PeerId::from("not-a-peer-id");
        let zone = vocabulary::ZoneName::from("r");
        let index = vocabulary::ReplicaSliceIndex(2);
        state.dispatch_net_command(vocabulary::NetCommand::FetchReplicaSlice {
            peer_id: peer.clone(),
            zone: zone.clone(),
            index,
        });
        let Ok(vocabulary::Incoming::Net(vocabulary::NetEvent::ReplicaSyncRequestFailed {
            from,
            request,
        })) = rx.try_recv()
        else {
            panic!("expected a zone sync failure");
        };
        assert_eq!(from, peer);
        assert_eq!(request, vocabulary::ReplicaRequest::Slice { zone, index });
    }
}
