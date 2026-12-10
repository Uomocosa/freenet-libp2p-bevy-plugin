use atomic_delegate_macros::atomic_delegates;

use crate::p2p;
use vocabulary;

pub struct ZoneSubscriptions {
    pub game: vocabulary::GameId,
    pub held: p2p::HeldZones,
}

impl ZoneSubscriptions {
    #[must_use]
    pub fn new(game: vocabulary::GameId) -> Self {
        Self {
            game,
            held: p2p::HeldZones::default(),
        }
    }
}

impl ZoneSubscriptions {
    pub fn hold(&mut self, zone: vocabulary::ZoneName, role: p2p::ZoneHolder) -> p2p::Held {
        let held_zone = zone;
        self.held.hold(&held_zone, role)
    }
}

#[rustfmt::skip]
impl ZoneSubscriptions {
    pub fn release(&mut self, zone: &vocabulary::ZoneName, role: p2p::ZoneHolder) -> p2p::Released { self.held.release(zone, role) }
    pub fn by_topic(&self) -> impl Iterator<Item = (vocabulary::Topic, &vocabulary::ZoneName)> {
        self.held.keys()
            .map(|zone| (self.zone_topic(zone), zone))
    }
    #[must_use]
    pub fn zone_topic(&self, zone: &vocabulary::ZoneName) -> vocabulary::Topic { vocabulary::Topic::from_zone(&self.game, zone) }
}

#[atomic_delegates]
impl ZoneSubscriptions {
    pub fn joined(&self) -> impl Iterator<Item = &vocabulary::ZoneName> {}
    pub fn zone(&self, topic: &vocabulary::Topic) -> Option<&vocabulary::ZoneName> {}
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;
    use vocabulary;

    #[test]
    fn test_usage() {
        let zone = vocabulary::ZoneName::from("zone-a");
        let mut zones = testing::zone_subscriptions("game");
        let topic = zones.zone_topic(&zone);
        assert_eq!(zones.zone(&topic), None);
        assert!(zones.joined().next().is_none());
        assert!(matches!(
            zones.hold(zone.clone(), p2p::ZoneHolder::Member),
            p2p::Held::First
        ));
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert_eq!(zones.joined().next(), Some(&zone));
        assert!(matches!(
            zones.release(&zone, p2p::ZoneHolder::Member),
            p2p::Released::Last
        ));
        assert_eq!(zones.zone(&topic), None);
        assert!(zones.joined().next().is_none());
    }

    #[test]
    fn watching_registers_the_topic_without_joining_the_zone() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = vocabulary::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        assert!(matches!(
            zones.hold(zone.clone(), p2p::ZoneHolder::Spectator),
            p2p::Held::First
        ));
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert!(zones.joined().next().is_none());
        assert!(matches!(
            zones.release(&zone, p2p::ZoneHolder::Spectator),
            p2p::Released::Last
        ));
        assert_eq!(zones.zone(&topic), None);
        assert!(zones.joined().next().is_none());
    }

    #[test]
    fn a_second_watch_keeps_the_zone_after_one_unwatch() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = vocabulary::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        zones.hold(zone.clone(), p2p::ZoneHolder::Spectator);
        zones.hold(zone.clone(), p2p::ZoneHolder::Spectator);
        assert!(matches!(
            zones.release(&zone, p2p::ZoneHolder::Spectator),
            p2p::Released::StillHeld { holds: 1 }
        ));
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert!(matches!(
            zones.release(&zone, p2p::ZoneHolder::Spectator),
            p2p::Released::Last
        ));
        assert_eq!(zones.zone(&topic), None);
        assert!(zones.held.is_empty());
    }

    #[test]
    fn unwatching_an_unknown_zone_changes_nothing() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = vocabulary::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        assert!(matches!(
            zones.release(&zone, p2p::ZoneHolder::Spectator),
            p2p::Released::NotHeld
        ));
        assert_eq!(zones.zone(&topic), None);
        assert!(zones.held.is_empty());
    }

    #[test]
    fn a_second_watch_keeps_a_joined_zone_after_one_unwatch() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = vocabulary::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        zones.hold(zone.clone(), p2p::ZoneHolder::Spectator);
        zones.hold(zone.clone(), p2p::ZoneHolder::Spectator);
        zones.hold(zone.clone(), p2p::ZoneHolder::Member);
        assert!(matches!(
            zones.release(&zone, p2p::ZoneHolder::Spectator),
            p2p::Released::StillHeld { holds: 2 }
        ));
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert!(matches!(
            zones.release(&zone, p2p::ZoneHolder::Spectator),
            p2p::Released::StillHeld { holds: 1 }
        ));
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert_eq!(zones.joined().next(), Some(&zone));
        assert!(matches!(
            zones.release(&zone, p2p::ZoneHolder::Member),
            p2p::Released::Last
        ));
        assert_eq!(zones.zone(&topic), None);
        assert!(zones.joined().next().is_none());
    }

    #[test]
    fn unwatching_a_joined_zone_keeps_the_topic_and_the_join() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = vocabulary::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        zones.hold(zone.clone(), p2p::ZoneHolder::Spectator);
        zones.hold(zone.clone(), p2p::ZoneHolder::Member);
        assert!(matches!(
            zones.release(&zone, p2p::ZoneHolder::Spectator),
            p2p::Released::StillHeld { holds: 1 }
        ));
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert_eq!(zones.joined().next(), Some(&zone));
    }

    #[test]
    fn leaving_a_watched_zone_keeps_the_watched_topic() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = vocabulary::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        zones.hold(zone.clone(), p2p::ZoneHolder::Member);
        zones.hold(zone.clone(), p2p::ZoneHolder::Spectator);
        assert!(matches!(
            zones.release(&zone, p2p::ZoneHolder::Member),
            p2p::Released::StillHeld { holds: 1 }
        ));
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert!(zones.joined().next().is_none());
        assert!(matches!(
            zones.release(&zone, p2p::ZoneHolder::Spectator),
            p2p::Released::Last
        ));
        assert_eq!(zones.zone(&topic), None);
    }
}
