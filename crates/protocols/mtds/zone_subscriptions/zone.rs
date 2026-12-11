use crate::p2p;
use vocabulary;

pub fn zone<'a>(
    zones: &'a p2p::ZoneSubscriptions,
    topic: &vocabulary::Topic,
) -> Option<&'a vocabulary::ZoneName> {
    zones
        .by_topic()
        .find(|(candidate, _)| candidate == topic)
        .map(|(_, zone)| zone)
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = vocabulary::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        assert_eq!(zones.zone(&topic), None);
        zones.hold(zone.clone(), p2p::ZoneHolder::Member);
        assert_eq!(zones.zone(&topic), Some(&zone));
    }
}
