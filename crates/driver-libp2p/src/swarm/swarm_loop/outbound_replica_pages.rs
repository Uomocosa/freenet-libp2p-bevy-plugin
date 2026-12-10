use std::collections::HashMap;

use atomic_delegate_macros::atomic_delegates;

use crate::swarm;
use freenet_libp2p_bevy_core::p2p;
use vocabulary;

#[derive(Default)]
pub struct OutboundReplicaPages {
    pub(crate) pages:
        HashMap<(vocabulary::PeerId, vocabulary::ZoneName), swarm::swarm_loop::ReplicaPages>,
    pub(crate) requesters: HashMap<p2p::ReplyId, (vocabulary::PeerId, vocabulary::ZoneName)>,
}

#[atomic_delegates]
impl OutboundReplicaPages {
    pub fn cache(
        &mut self,
        id: p2p::ReplyId,
        zone: &vocabulary::ZoneName,
        data: &[u8],
    ) -> Option<vocabulary::PeerId> {
    }
    pub fn serve_page(
        &mut self,
        from: &vocabulary::PeerId,
        zone: &vocabulary::ZoneName,
        page: u32,
    ) -> swarm::ReplicaWireResponse {
    }
}

#[rustfmt::skip]
impl OutboundReplicaPages {
    pub fn forget(&mut self, from: &vocabulary::PeerId, zone: &vocabulary::ZoneName) { self.pages.remove(&(from.clone(), zone.clone())); }
    pub fn page(&self, from: &vocabulary::PeerId, zone: &vocabulary::ZoneName) -> Option<swarm::swarm_loop::ReplicaPages> { self.pages.get(&(from.clone(), zone.clone())).cloned() }
    pub fn remember(&mut self, id: p2p::ReplyId, from: vocabulary::PeerId, zone: vocabulary::ZoneName) { self.requesters.insert(id, (from, zone)); }
}

#[cfg(test)]
mod tests {
    use crate::swarm;
    use freenet_libp2p_bevy_core::p2p;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut pages = swarm::swarm_loop::OutboundReplicaPages::default();
        let id = p2p::ReplyId(1);
        let from = vocabulary::PeerId::from("peer");
        let zone = vocabulary::ZoneName::from("zone");
        pages.remember(id, from.clone(), zone.clone());
        assert_eq!(
            pages.cache(id, &zone, &vec![4; 120 * 1024]),
            Some(from.clone())
        );
        let reply = pages.serve_page(&from, &zone, 0);
        assert!(
            matches!(reply, swarm::ReplicaWireResponse::Page { total: 3, data, .. } if data.len() == 48 * 1024)
        );
        assert!(matches!(
            pages.serve_page(&from, &zone, 2),
            swarm::ReplicaWireResponse::Page { page: 2, total: 3, data, .. } if data.len() == 24 * 1024
        ));
        assert!(matches!(
            pages.serve_page(&from, &zone, 3),
            swarm::ReplicaWireResponse::Missing { .. }
        ));
    }
}
