use std::collections::HashMap;

use libp2p::request_response::ResponseChannel;

use crate::swarm;
use freenet_libp2p_bevy_core::p2p;

#[derive(Default)]
pub struct PendingSnapshotReplies {
    pending: HashMap<p2p::ReplyId, ResponseChannel<swarm::ReplicaWireResponse>>,
    next_id: u64,
}

impl PendingSnapshotReplies {
    pub fn insert(&mut self, channel: ResponseChannel<swarm::ReplicaWireResponse>) -> p2p::ReplyId {
        self.next_id = self.next_id.saturating_add(1);
        self.pending.insert(p2p::ReplyId(self.next_id), channel);
        p2p::ReplyId(self.next_id)
    }
}

#[rustfmt::skip]
impl PendingSnapshotReplies {
    pub fn remove(&mut self, id: p2p::ReplyId) -> Option<ResponseChannel<swarm::ReplicaWireResponse>> { self.pending.remove(&id) }
}

// no test_usage necessary
