use crate::identity;
use crate::p2p;

pub fn zone<'a>(
    zones: &'a p2p::ZoneSubscriptions,
    topic: &identity::Topic,
) -> Option<&'a identity::ZoneName> {
    zones
        .by_topic()
        .find(|(candidate, _)| candidate == topic)
        .map(|(_, zone)| zone)
}

#[cfg(test)]
mod tests {
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = identity::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        assert_eq!(zones.zone(&topic), None);
        zones.hold(zone.clone(), p2p::ZoneHolder::Member);
        assert_eq!(zones.zone(&topic), Some(&zone));
    }
}
