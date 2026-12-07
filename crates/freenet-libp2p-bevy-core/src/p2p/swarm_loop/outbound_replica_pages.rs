use std::collections::HashMap;

use atomic_delegate_macros::atomic_delegates;

use crate::identity;
use crate::p2p;

#[derive(Default)]
pub struct OutboundReplicaPages {
    pub(crate) pages:
        HashMap<(identity::PeerId, identity::ZoneName), p2p::swarm_loop::ReplicaPages>,
    pub(crate) requesters: HashMap<p2p::ReplyId, (identity::PeerId, identity::ZoneName)>,
}

#[atomic_delegates]
impl OutboundReplicaPages {
    pub fn cache(
        &mut self,
        id: p2p::ReplyId,
        zone: &identity::ZoneName,
        data: &[u8],
    ) -> Option<identity::PeerId> {
    }
    pub fn serve_page(
        &mut self,
        from: &identity::PeerId,
        zone: &identity::ZoneName,
        page: u32,
    ) -> p2p::ReplicaWireResponse {
    }
}

#[rustfmt::skip]
impl OutboundReplicaPages {
    pub fn forget(&mut self, from: &identity::PeerId, zone: &identity::ZoneName) { self.pages.remove(&(from.clone(), zone.clone())); }
    pub fn page(&self, from: &identity::PeerId, zone: &identity::ZoneName) -> Option<p2p::swarm_loop::ReplicaPages> { self.pages.get(&(from.clone(), zone.clone())).cloned() }
    pub fn remember(&mut self, id: p2p::ReplyId, from: identity::PeerId, zone: identity::ZoneName) { self.requesters.insert(id, (from, zone)); }
}

#[cfg(test)]
mod tests {
    use crate::identity;
    use crate::p2p;

    #[test]
    fn test_usage() {
        let mut pages = p2p::swarm_loop::OutboundReplicaPages::default();
        let id = p2p::ReplyId(1);
        let from = identity::PeerId::from("peer");
        let zone = identity::ZoneName::from("zone");
        pages.remember(id, from.clone(), zone.clone());
        assert_eq!(
            pages.cache(id, &zone, &vec![4; 120 * 1024]),
            Some(from.clone())
        );
        let reply = pages.serve_page(&from, &zone, 0);
        assert!(
            matches!(reply, p2p::ReplicaWireResponse::Page { total: 3, data, .. } if data.len() == 48 * 1024)
        );
        assert!(matches!(
            pages.serve_page(&from, &zone, 2),
            p2p::ReplicaWireResponse::Page { page: 2, total: 3, data, .. } if data.len() == 24 * 1024
        ));
        assert!(matches!(
            pages.serve_page(&from, &zone, 3),
            p2p::ReplicaWireResponse::Missing { .. }
        ));
    }
}
