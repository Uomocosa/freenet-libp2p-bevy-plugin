use derive_more::{Deref, From};
use serde::{Deserialize, Serialize};

/// Hash identifying a content payload.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Deref, From,
)]
#[from(forward)]
pub struct ContentHash(pub String);

#[cfg(test)]
mod tests {
    use super::ContentHash;

    #[test]
    fn test_usage() {
        assert_eq!(ContentHash::from("hash").as_str(), "hash");
    }
}
