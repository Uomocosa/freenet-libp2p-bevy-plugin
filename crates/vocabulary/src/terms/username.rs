use derive_more::{Deref, Display, From};
use serde::{Deserialize, Serialize};

/// A player's display name.
#[derive(
    Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize, Deref, Display, From,
)]
#[cfg_attr(feature = "bevy", derive(bevy_reflect::Reflect))]
#[from(forward)]
pub struct Username(pub String);

#[cfg(test)]
mod tests {
    use super::Username;

    #[test]
    fn test_usage() {
        assert_eq!(Username::from("ada").as_str(), "ada");
    }
}
