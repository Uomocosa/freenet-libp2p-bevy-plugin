use crate::p2p;
use vocabulary;

#[must_use]
pub fn zone_subscriptions(game: &str) -> p2p::ZoneSubscriptions {
    p2p::ZoneSubscriptions::new(vocabulary::GameId::from(game))
}

#[cfg(test)]
mod tests {
    use vocabulary;

    use super::zone_subscriptions;

    #[test]
    fn test_usage() {
        let subscriptions = zone_subscriptions("game");
        assert_eq!(subscriptions.game, vocabulary::GameId::from("game"));
        assert!(subscriptions.joined().next().is_none());
        assert!(subscriptions.held.is_empty());
        assert!(subscriptions.by_topic().next().is_none());
    }
}
