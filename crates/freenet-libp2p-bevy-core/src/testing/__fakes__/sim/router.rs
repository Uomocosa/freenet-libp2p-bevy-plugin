use atomic_delegate_macros::atomic_delegates;

use crate::identity;
use crate::p2p;
use crate::testing;

pub struct Router {
    pub router: testing::PeerMessageRouter,
    pub links: testing::LinkTable,
}

impl Router {
    #[must_use]
    pub fn new(game: identity::GameId) -> Self {
        Self {
            router: testing::PeerMessageRouter::new(game),
            links: testing::LinkTable::new(),
        }
    }
}

#[atomic_delegates]
impl Router {
    #[must_use]
    pub fn schedule_routed_events(
        &self,
        routed_events: Vec<testing::RoutedEvent>,
    ) -> Vec<(u64, testing::RoutedEvent)> {
    }
}

impl Router {
    pub(crate) const fn sender(event: &p2p::Libp2pEvent) -> Option<&identity::PeerId> {
        match event {
            p2p::Libp2pEvent::Gossip { from, .. }
            | p2p::Libp2pEvent::PeerExchange { from, .. }
            | p2p::Libp2pEvent::SnapshotRequest { from, .. }
            | p2p::Libp2pEvent::SnapshotPart { from, .. }
            | p2p::Libp2pEvent::SnapshotMissing { from, .. }
            | p2p::Libp2pEvent::ReplicaSyncRequestFailed { from, .. }
            | p2p::Libp2pEvent::ReplicaSliceRequest { from, .. }
            | p2p::Libp2pEvent::ReplicaSlice { from, .. } => Some(from),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Router;
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut sim = Router::new(identity::GameId::from("game"));
        let publisher = testing::registered_peer(&mut sim.router, "a");
        let subscriber = testing::registered_peer(&mut sim.router, "b");
        let _ = testing::dial(&mut sim.router, &publisher, &subscriber);
        let _ = testing::subscribe(&mut sim.router, &subscriber, "news");
        let routed = sim.router.route(
            &publisher,
            p2p::Libp2pCommand::Publish {
                topic: identity::Topic::from("news"),
                data: vec![1],
            },
        );
        assert_eq!(sim.schedule_routed_events(routed).len(), 1);
    }

    #[test]
    fn a_partitioned_link_drops_events_until_it_is_healed() {
        let mut sim = Router::new(identity::GameId::from("game"));
        let publisher = testing::registered_peer(&mut sim.router, "a");
        let subscriber = testing::registered_peer(&mut sim.router, "b");
        let _ = testing::dial(&mut sim.router, &publisher, &subscriber);
        let _ = testing::subscribe(&mut sim.router, &subscriber, "news");
        let routed = sim.router.route(
            &publisher,
            p2p::Libp2pCommand::Publish {
                topic: identity::Topic::from("news"),
                data: vec![1],
            },
        );
        sim.links.partition(&publisher, &subscriber);
        assert_eq!(sim.schedule_routed_events(routed.clone()), Vec::new());
        sim.links.heal(&publisher, &subscriber);
        assert_eq!(sim.schedule_routed_events(routed).len(), 1);
    }

    #[test]
    fn link_latency_becomes_the_delivery_step_offset() {
        let mut sim = Router::new(identity::GameId::from("game"));
        let publisher = testing::registered_peer(&mut sim.router, "a");
        let subscriber = testing::registered_peer(&mut sim.router, "b");
        let _ = testing::dial(&mut sim.router, &publisher, &subscriber);
        let _ = testing::subscribe(&mut sim.router, &subscriber, "news");
        let routed = sim.router.route(
            &publisher,
            p2p::Libp2pCommand::Publish {
                topic: identity::Topic::from("news"),
                data: vec![1],
            },
        );
        sim.links.set_latency(&publisher, &subscriber, 3);
        let scheduled = sim.schedule_routed_events(routed);
        assert_eq!(scheduled.first().map(|(offset, _)| *offset), Some(3));
    }

    #[test]
    fn events_without_a_sender_are_never_dropped() {
        let mut sim = Router::new(identity::GameId::from("game"));
        let peer = testing::registered_peer(&mut sim.router, "a");
        sim.links.partition(&peer, &peer);
        let routed = sim.router.route(
            &peer,
            p2p::Libp2pCommand::PutHistoryRecord {
                id: testing::manifest("record"),
                value: vec![1],
                ttl: std::time::Duration::from_secs(90),
            },
        );
        assert_eq!(sim.schedule_routed_events(routed).len(), 1);
    }
}
