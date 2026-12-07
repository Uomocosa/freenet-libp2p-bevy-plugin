use std::collections::HashMap;

use crate::identity;

pub struct ZoneSubscriptions {
    pub game: identity::GameId,
    pub by_topic: HashMap<identity::Topic, identity::ZoneName>,
    pub joined: identity::Zone,
    pub watched: HashMap<identity::ZoneName, u32>,
}

impl ZoneSubscriptions {
    #[must_use]
    pub fn new(game: identity::GameId) -> Self {
        Self {
            game,
            by_topic: HashMap::new(),
            joined: identity::Zone::Global,
            watched: HashMap::new(),
        }
    }
}

impl ZoneSubscriptions {
    pub fn register(&mut self, topic: &identity::Topic, zone: identity::ZoneName) {
        self.by_topic.insert(topic.clone(), zone.clone());
        self.joined = identity::Zone::Restricted(zone);
    }
    pub fn unregister(&mut self, topic: &identity::Topic) {
        let Some(zone) = self.by_topic.get(topic).cloned() else {
            return;
        };
        if self.joined.restricted() == Some(&zone) {
            self.joined = identity::Zone::Global;
        }
        if !self.watched.contains_key(&zone) {
            self.by_topic.remove(topic);
        }
    }
    pub fn watch(&mut self, topic: &identity::Topic, zone: identity::ZoneName) {
        self.by_topic.insert(topic.clone(), zone.clone());
        let watchers = self.watched.entry(zone).or_insert(0);
        *watchers = watchers.saturating_add(1);
    }
    pub fn unwatch(&mut self, topic: &identity::Topic, zone: &identity::ZoneName) -> bool {
        let Some(remaining) = self.remaining_watchers_after_unwatch(zone) else {
            return false;
        };
        if remaining == 0 {
            self.release_unwatched_zone(topic, zone);
        }
        remaining == 0
    }
}

#[rustfmt::skip]
impl ZoneSubscriptions {
    #[must_use]
    pub fn zone(&self, topic: &identity::Topic) -> Option<&identity::ZoneName> {
        self.by_topic.get(topic)
    }
    #[must_use]
    pub fn zone_topic(&self, zone: &identity::ZoneName) -> identity::Topic {
        identity::Topic::from_zone(&self.game, zone)
    }
}

impl ZoneSubscriptions {
    pub(crate) fn remaining_watchers_after_unwatch(
        &mut self,
        zone: &identity::ZoneName,
    ) -> Option<u32> {
        let watchers = self.watched.get_mut(zone)?;
        *watchers = watchers.saturating_sub(1);
        Some(*watchers)
    }
    pub(crate) fn release_unwatched_zone(
        &mut self,
        topic: &identity::Topic,
        zone: &identity::ZoneName,
    ) {
        self.watched.remove(zone);
        if self.joined.restricted() != Some(zone) {
            self.by_topic.remove(topic);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::identity;
    use crate::testing;

    #[test]
    fn test_usage() {
        let zone = identity::ZoneName::from("zone-a");
        let mut zones = testing::zone_subscriptions("game");
        let topic = zones.zone_topic(&zone);
        assert_eq!(zones.zone(&topic), None);
        assert_eq!(zones.joined, identity::Zone::Global);
        zones.register(&topic, zone.clone());
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert_eq!(zones.joined, identity::Zone::Restricted(zone));
        zones.unregister(&topic);
        assert_eq!(zones.zone(&topic), None);
        assert_eq!(zones.joined, identity::Zone::Global);
    }

    #[test]
    fn watching_registers_the_topic_without_joining_the_zone() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = identity::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        zones.watch(&topic, zone.clone());
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert_eq!(zones.joined, identity::Zone::Global);
        zones.unwatch(&topic, &zone);
        assert_eq!(zones.zone(&topic), None);
        assert_eq!(zones.joined, identity::Zone::Global);
    }

    #[test]
    fn a_second_watch_keeps_the_zone_after_one_unwatch() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = identity::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        zones.watch(&topic, zone.clone());
        zones.watch(&topic, zone.clone());
        assert!(!zones.unwatch(&topic, &zone));
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert!(zones.unwatch(&topic, &zone));
        assert_eq!(zones.zone(&topic), None);
        assert!(!zones.watched.contains_key(&zone));
    }

    #[test]
    fn unwatching_an_unknown_zone_changes_nothing() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = identity::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        assert!(!zones.unwatch(&topic, &zone));
        assert_eq!(zones.zone(&topic), None);
        assert!(zones.watched.is_empty());
    }

    #[test]
    fn a_second_watch_keeps_a_joined_zone_after_one_unwatch() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = identity::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        zones.watch(&topic, zone.clone());
        zones.watch(&topic, zone.clone());
        zones.register(&topic, zone.clone());
        assert!(!zones.unwatch(&topic, &zone));
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert!(zones.unwatch(&topic, &zone));
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert_eq!(zones.joined, identity::Zone::Restricted(zone));
        zones.unregister(&topic);
        assert_eq!(zones.zone(&topic), None);
        assert_eq!(zones.joined, identity::Zone::Global);
    }

    #[test]
    fn unwatching_a_joined_zone_keeps_the_topic_and_the_join() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = identity::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        zones.watch(&topic, zone.clone());
        zones.register(&topic, zone.clone());
        zones.unwatch(&topic, &zone);
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert_eq!(zones.joined, identity::Zone::Restricted(zone));
    }

    #[test]
    fn leaving_a_watched_zone_keeps_the_watched_topic() {
        let mut zones = testing::zone_subscriptions("game");
        let zone = identity::ZoneName::from("zone-a");
        let topic = zones.zone_topic(&zone);
        zones.register(&topic, zone.clone());
        zones.watch(&topic, zone.clone());
        zones.unregister(&topic);
        assert_eq!(zones.zone(&topic), Some(&zone));
        assert_eq!(zones.joined, identity::Zone::Global);
        zones.unwatch(&topic, &zone);
        assert_eq!(zones.zone(&topic), None);
    }
}
