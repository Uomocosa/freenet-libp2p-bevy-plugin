use crate::identity;
use crate::p2p;

pub fn joined(zones: &p2p::ZoneSubscriptions) -> impl Iterator<Item = &identity::ZoneName> {
    zones
        .held
        .iter()
        .filter(|(_, roles)| roles.contains(&p2p::ZoneHolder::Member))
        .map(|(zone, _)| zone)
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
        assert_eq!(zones.joined().next(), None);
        zones.hold(zone.clone(), p2p::ZoneHolder::Member);
        assert_eq!(zones.joined().next(), Some(&zone));
    }
}
