use crate::identity;
use crate::p2p;
use crate::testing;

pub fn route(
    router: &mut testing::PeerMessageRouter,
    from: &identity::PeerId,
    command: p2p::NetCommand,
) -> Vec<testing::RoutedEvent> {
    if !router.registered_peers.contains(from) {
        return Vec::new();
    }
    match command {
        p2p::NetCommand::Dial(peer) => router.connect_dial_target(from, peer),
        command @ (p2p::NetCommand::Subscribe { .. }
        | p2p::NetCommand::Unsubscribe { .. }
        | p2p::NetCommand::SubscribeZone { .. }
        | p2p::NetCommand::UnsubscribeZone { .. }
        | p2p::NetCommand::WatchZone { .. }
        | p2p::NetCommand::UnwatchZone { .. }) => router.update_peer_subscriptions(from, command),
        command @ (p2p::NetCommand::PutHistoryRecord { .. }
        | p2p::NetCommand::GetHistoryRecord { .. }
        | p2p::NetCommand::MeasureHistoryStore
        | p2p::NetCommand::RemoveHistoryRecords { .. }) => {
            router.serve_history_command(from, command)
        }
        command @ (p2p::NetCommand::FetchReplica { .. }
        | p2p::NetCommand::FetchReplicaSlice { .. }
        | p2p::NetCommand::RespondReplicaRequest { .. }) => {
            router.serve_replica_sync_command(from, command)
        }
        command @ (p2p::NetCommand::Publish { .. } | p2p::NetCommand::PeerExchange { .. }) => {
            router.fan_out_peer_message(from, command)
        }
        p2p::NetCommand::AddReachablePeer(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::route;
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut router = testing::PeerMessageRouter::new(identity::GameId::from("game"));
        let dialer = testing::registered_peer(&mut router, "a");
        let _ = testing::registered_peer(&mut router, "b");
        let events = route(
            &mut router,
            &dialer,
            p2p::NetCommand::Dial(identity::Peer {
                id: identity::PeerId::from("b"),
                addrs: Vec::new(),
            }),
        );
        assert_eq!(events.len(), 4);
    }

    #[test]
    fn commands_from_unregistered_peers_are_dropped() {
        let mut router = testing::PeerMessageRouter::new(identity::GameId::from("game"));
        let _ = testing::registered_peer(&mut router, "b");
        let events = route(
            &mut router,
            &identity::PeerId::from("ghost"),
            p2p::NetCommand::Dial(identity::Peer {
                id: identity::PeerId::from("b"),
                addrs: Vec::new(),
            }),
        );
        assert_eq!(events, Vec::new());
        let events = route(
            &mut router,
            &identity::PeerId::from("ghost"),
            p2p::NetCommand::MeasureHistoryStore,
        );
        assert_eq!(events, Vec::new());
    }

    #[test]
    fn add_reachable_peer_has_no_effect() {
        let mut router = testing::PeerMessageRouter::new(identity::GameId::from("game"));
        let dialer = testing::registered_peer(&mut router, "a");
        let peer = identity::Peer {
            id: identity::PeerId::from("relay"),
            addrs: vec![identity::PeerAddr::from("/ip4/1/tcp/4001")],
        };
        assert_eq!(
            route(
                &mut router,
                &dialer,
                p2p::NetCommand::AddReachablePeer(peer)
            ),
            Vec::new()
        );
    }
}
