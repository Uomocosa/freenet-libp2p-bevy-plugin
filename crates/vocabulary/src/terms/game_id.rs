use derive_more::{Deref, Display, From};
use serde::{Deserialize, Serialize};

/// The namespace a game's topics and contract state live in.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Deref, Display, From)]
#[from(forward)]
pub struct GameId(pub String);

impl GameId {
    #[must_use]
    pub fn generate_new_random_game_id() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let digest = blake3::hash(format!("{nanos}-{}", std::process::id()).as_bytes());
        Self(digest.to_hex().as_str().chars().take(16).collect())
    }
}

#[rustfmt::skip]
impl GameId {
    #[must_use]
    pub fn contract_params(&self) -> Vec<u8> { self.as_bytes().to_vec() }
}

#[cfg(test)]
mod tests {
    use super::GameId;

    #[test]
    fn test_usage() {
        assert_eq!(GameId::from("game").as_str(), "game");
    }
}
