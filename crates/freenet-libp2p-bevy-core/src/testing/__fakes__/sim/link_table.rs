use std::collections::BTreeMap;

use crate::identity;
use crate::testing;

#[derive(Default)]
pub struct LinkTable {
    links: BTreeMap<(identity::PeerId, identity::PeerId), testing::NetworkLink>,
    fallback: testing::NetworkLink,
}

impl LinkTable {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl LinkTable {
    pub fn set_latency(
        &mut self,
        first: &identity::PeerId,
        second: &identity::PeerId,
        latency_steps: u32,
    ) {
        let pair = Self::ordered_pair(first, second);
        self.links.entry(pair).or_default().latency_steps = latency_steps;
    }

    pub fn partition(&mut self, first: &identity::PeerId, second: &identity::PeerId) {
        let pair = Self::ordered_pair(first, second);
        self.links.entry(pair).or_default().is_partitioned = true;
    }

    pub fn heal(&mut self, first: &identity::PeerId, second: &identity::PeerId) {
        let pair = Self::ordered_pair(first, second);
        self.links.remove(&pair);
    }

    pub fn heal_all(&mut self) {
        self.links.clear();
        self.fallback = testing::NetworkLink::default();
    }

    #[must_use]
    pub fn link(
        &self,
        first: &identity::PeerId,
        second: &identity::PeerId,
    ) -> testing::NetworkLink {
        let pair = Self::ordered_pair(first, second);
        self.links.get(&pair).copied().unwrap_or(self.fallback)
    }
}

#[rustfmt::skip]
impl LinkTable {
    pub const fn set_fallback(&mut self, fallback: testing::NetworkLink) { self.fallback = fallback; }
}

impl LinkTable {
    pub(crate) fn ordered_pair(
        first: &identity::PeerId,
        second: &identity::PeerId,
    ) -> (identity::PeerId, identity::PeerId) {
        if first <= second {
            (first.clone(), second.clone())
        } else {
            (second.clone(), first.clone())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LinkTable;
    use crate::identity;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut links = LinkTable::new();
        let first = identity::PeerId::from("a");
        let second = identity::PeerId::from("b");
        assert_eq!(links.link(&first, &second).latency_steps, 0);
        links.set_latency(&first, &second, 3);
        assert_eq!(links.link(&second, &first).latency_steps, 3);
        links.partition(&first, &second);
        assert!(links.link(&second, &first).is_partitioned);
        links.heal(&first, &second);
        assert!(!links.link(&first, &second).is_partitioned);
    }

    #[test]
    fn the_fallback_covers_links_without_an_entry() {
        let mut links = LinkTable::new();
        let first = identity::PeerId::from("a");
        let second = identity::PeerId::from("b");
        links.set_fallback(testing::NetworkLink {
            latency_steps: 2,
            is_partitioned: true,
        });
        let link = links.link(&first, &second);
        assert_eq!(link.latency_steps, 2);
        assert!(link.is_partitioned);
    }

    #[test]
    fn healing_every_link_clears_entries_and_the_fallback() {
        let mut links = LinkTable::new();
        let first = identity::PeerId::from("a");
        let second = identity::PeerId::from("b");
        links.set_latency(&first, &second, 2);
        links.set_fallback(testing::NetworkLink {
            latency_steps: 1,
            is_partitioned: true,
        });
        links.heal_all();
        let link = links.link(&first, &second);
        assert_eq!(link.latency_steps, 0);
        assert!(!link.is_partitioned);
    }
}
