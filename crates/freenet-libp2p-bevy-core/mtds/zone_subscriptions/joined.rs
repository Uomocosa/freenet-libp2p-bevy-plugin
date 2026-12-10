use crate::p2p;
use vocabulary;

pub fn joined(zones: &p2p::ZoneSubscriptions) -> impl Iterator<Item = &vocabulary::ZoneName> {
    zones
        .held
        .iter()
        .filter(|(_, roles)| roles.contains(&p2p::ZoneHolder::Member))
        .map(|(zone, _)| zone)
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
        assert_eq!(zones.joined().next(), None);
        zones.hold(zone.clone(), p2p::ZoneHolder::Member);
        assert_eq!(zones.joined().next(), Some(&zone));
    }
}
