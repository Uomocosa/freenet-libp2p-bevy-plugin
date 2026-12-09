use crate::identity;
use crate::p2p;

#[must_use]
pub fn zone_subscriptions(game: &str) -> p2p::ZoneSubscriptions {
    p2p::ZoneSubscriptions::new(identity::GameId::from(game))
}

#[cfg(test)]
mod tests {
    use crate::identity;

    use super::zone_subscriptions;

    #[test]
    fn test_usage() {
        let subscriptions = zone_subscriptions("game");
        assert_eq!(subscriptions.game, identity::GameId::from("game"));
        assert!(subscriptions.joined().next().is_none());
        assert!(subscriptions.held.is_empty());
        assert!(subscriptions.by_topic().next().is_none());
    }
}
