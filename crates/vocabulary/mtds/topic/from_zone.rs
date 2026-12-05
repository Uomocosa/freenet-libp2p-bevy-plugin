use crate::GameId;
use crate::Topic;
use crate::ZoneName;

#[must_use]
pub fn from_zone(game: &GameId, zone: &ZoneName) -> Topic {
    let path = format!("{game}/zone/{zone}");
    Topic::from(path)
}

#[cfg(test)]
mod tests {
    use super::from_zone;
    use crate::GameId;
    use crate::ZoneName;

    #[test]
    fn test_usage() {
        let topic = from_zone(&GameId::from("game/id"), &ZoneName::from("zone-a"));
        assert_eq!(topic.as_str(), "game/id/zone/zone-a");
    }
}
