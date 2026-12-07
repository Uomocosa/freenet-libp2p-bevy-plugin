use crate::swarm;
use freenet_libp2p_bevy_core::identity;

pub fn serve_page(
    pages: &mut swarm::swarm_loop::OutboundReplicaPages,
    from: &identity::PeerId,
    zone: &identity::ZoneName,
    page: u32,
) -> swarm::ReplicaWireResponse {
    let missing = || swarm::ReplicaWireResponse::Missing { zone: zone.clone() };
    let Some(owned) = pages.page(from, zone) else {
        return missing();
    };
    let total = owned.total;
    if page >= total {
        return missing();
    }
    let Some(data) = owned.page(page) else {
        return missing();
    };
    if page.saturating_add(1) == total {
        pages.forget(from, zone);
    }
    swarm::ReplicaWireResponse::Page {
        zone: zone.clone(),
        page,
        total,
        data,
    }
}

#[cfg(test)]
mod tests {
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;

    use super::serve_page;
    use crate::swarm;

    #[test]
    fn test_usage() {
        let mut pages = swarm::swarm_loop::OutboundReplicaPages::default();
        let from = identity::PeerId::from("peer");
        let zone = identity::ZoneName::from("zone");
        pages.remember(p2p::ReplyId(1), from.clone(), zone.clone());
        pages.cache(p2p::ReplyId(1), &zone, &vec![3; 120 * 1024]);
        assert!(matches!(
            serve_page(&mut pages, &from, &zone, 1),
            swarm::ReplicaWireResponse::Page {
                page: 1,
                total: 3,
                ..
            }
        ));
        pages.remember(p2p::ReplyId(2), from.clone(), zone.clone());
        pages.cache(p2p::ReplyId(2), &zone, &vec![3; 120 * 1024]);
        assert!(matches!(
            serve_page(&mut pages, &from, &zone, 2),
            swarm::ReplicaWireResponse::Page {
                page: 2,
                total: 3,
                ..
            }
        ));
        assert!(matches!(
            serve_page(&mut pages, &from, &zone, 2),
            swarm::ReplicaWireResponse::Missing { .. }
        ));
    }
}
