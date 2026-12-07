use crate::identity;
use crate::p2p;

pub fn cache(
    pages: &mut p2p::swarm_loop::OutboundReplicaPages,
    id: p2p::ReplyId,
    zone: &identity::ZoneName,
    data: &[u8],
) -> Option<identity::PeerId> {
    let (from, remembered_zone) = pages.requesters.remove(&id)?;
    if remembered_zone != *zone {
        return None;
    }
    pages.pages.insert(
        (from.clone(), zone.clone()),
        p2p::swarm_loop::ReplicaPages::from(data),
    );
    Some(from)
}

#[cfg(test)]
mod tests {
    use super::cache;
    use crate::identity;
    use crate::p2p;

    #[test]
    fn test_usage() {
        let mut pages = p2p::swarm_loop::OutboundReplicaPages::default();
        let from = identity::PeerId::from("peer");
        let zone = identity::ZoneName::from("zone");
        pages.remember(p2p::ReplyId(1), from.clone(), zone.clone());
        assert_eq!(
            cache(&mut pages, p2p::ReplyId(1), &zone, &[1, 2, 3]),
            Some(from)
        );
    }
}
