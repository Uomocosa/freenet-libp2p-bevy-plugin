use derive_more::{Deref, From};
use serde::{Deserialize, Serialize};

use crate::GameId;
use crate::UnixTime;
use crate::ZoneName;

/// Prefix identifying a zone's history stream.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Deref, From,
)]
#[cfg_attr(feature = "bevy", derive(bevy_ecs::component::Component))]
#[from(forward)]
pub struct HistoryKeyPrefix(pub String);

impl HistoryKeyPrefix {
    #[must_use]
    pub fn new(game: &GameId, zone: &ZoneName, created_at: UnixTime) -> Self {
        let digest = blake3::hash(
            format!(
                "{}/{}/{}",
                game.as_str(),
                zone.as_str(),
                created_at.as_secs()
            )
            .as_bytes(),
        );
        Self::from(digest.to_hex().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::HistoryKeyPrefix;
    use crate::GameId;
    use crate::UnixTime;
    use crate::ZoneName;

    #[test]
    fn test_usage() {
        let prefix = HistoryKeyPrefix::new(
            &GameId::from("game"),
            &ZoneName::from("zone"),
            UnixTime::from_secs(1),
        );
        assert_eq!(prefix.as_str().len(), 64);
    }
}
