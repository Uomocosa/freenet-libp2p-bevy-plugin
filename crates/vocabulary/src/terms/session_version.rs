use derive_more::Deref;
use serde::{Deserialize, Serialize};

/// The rules version every participant of a session must agree on.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Deref)]
pub struct SessionVersion(pub String);

#[cfg(test)]
mod tests {
    use crate::SessionVersion;

    #[test]
    fn test_usage() {
        let version = SessionVersion(String::from("v1"));
        assert_eq!(version.as_str(), "v1");
    }
}
