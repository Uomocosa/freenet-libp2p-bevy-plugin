use crate::p2p;

pub fn track_zone(
    command: &p2p::Libp2pCommand,
    subscriptions: &mut p2p::swarm_loop::ZoneSubscriptions,
) {
    match command {
        p2p::Libp2pCommand::SubscribeZone { zone } => {
            let topic = subscriptions.zone_topic(zone);
            subscriptions.register(&topic, zone.clone());
        }
        p2p::Libp2pCommand::UnsubscribeZone { zone } => {
            let topic = subscriptions.zone_topic(zone);
            subscriptions.unregister(&topic);
        }
        p2p::Libp2pCommand::WatchZone { zone } => {
            let topic = subscriptions.zone_topic(zone);
            subscriptions.watch(&topic, zone.clone());
        }
        p2p::Libp2pCommand::UnwatchZone { zone } => {
            let topic = subscriptions.zone_topic(zone);
            subscriptions.unwatch(&topic, zone);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::track_zone;
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut subscriptions = testing::zone_subscriptions("game");
        let zone = identity::ZoneName::from("zone-a");
        track_zone(
            &p2p::Libp2pCommand::SubscribeZone { zone: zone.clone() },
            &mut subscriptions,
        );
        assert_eq!(
            subscriptions.zone(&subscriptions.zone_topic(&zone).hash()),
            Some(&zone)
        );
        assert_eq!(subscriptions.joined, identity::Zone::Restricted(zone));
    }
}
