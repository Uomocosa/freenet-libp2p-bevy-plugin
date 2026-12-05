use crate::GameId;
use crate::Topic;
use crate::ZoneName;

#[must_use]
pub fn from_replica_sync(game: &GameId, zone: &ZoneName) -> Topic {
    let path = format!("{game}/zone/{zone}/sync");
    Topic::from(path)
}

#[cfg(test)]
mod tests {
    use super::from_replica_sync;
    use crate::GameId;
    use crate::ZoneName;

    #[test]
    fn test_usage() {
        let topic = from_replica_sync(&GameId::from("game"), &ZoneName::from("zone-a"));
        assert_eq!(topic.as_str(), "game/zone/zone-a/sync");
    }
}
