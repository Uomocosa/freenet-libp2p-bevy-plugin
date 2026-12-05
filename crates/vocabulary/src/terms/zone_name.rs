use derive_more::{Deref, Display, From};
use serde::{Deserialize, Serialize};

/// The name of a restricted zone.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Deref, Display, From,
)]
#[cfg_attr(feature = "bevy", derive(bevy_reflect::Reflect))]
#[cfg_attr(feature = "bevy", reflect(Hash))]
#[cfg_attr(feature = "bevy", derive(bevy_ecs::component::Component))]
#[from(forward)]
pub struct ZoneName(pub String);

#[cfg(test)]
mod tests {
    use super::ZoneName;

    #[test]
    fn test_usage() {
        assert_eq!(ZoneName::from("zone").as_str(), "zone");
    }
}
