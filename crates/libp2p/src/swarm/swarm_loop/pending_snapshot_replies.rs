use std::collections::HashMap;

use libp2p::request_response::ResponseChannel;

use crate::swarm;
use vocabulary;

#[derive(Default)]
pub struct PendingSnapshotReplies {
    pending: HashMap<vocabulary::ReplyId, ResponseChannel<swarm::ReplicaWireResponse>>,
    next_id: u64,
}

impl PendingSnapshotReplies {
    pub fn insert(
        &mut self,
        channel: ResponseChannel<swarm::ReplicaWireResponse>,
    ) -> vocabulary::ReplyId {
        self.next_id = self.next_id.saturating_add(1);
        self.pending
            .insert(vocabulary::ReplyId(self.next_id), channel);
        vocabulary::ReplyId(self.next_id)
    }
}

#[rustfmt::skip]
impl PendingSnapshotReplies {
    pub fn remove(&mut self, id: vocabulary::ReplyId) -> Option<ResponseChannel<swarm::ReplicaWireResponse>> { self.pending.remove(&id) }
}

// no test_usage necessary
