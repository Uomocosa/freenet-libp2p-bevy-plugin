use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::PeerId;
use crate::SessionVersion;

/// The rules version of a session and the peers that agreed to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionHeader {
    pub version: SessionVersion,
    pub participants: BTreeSet<PeerId>,
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::PeerId;
    use crate::SessionHeader;
    use crate::SessionVersion;

    #[test]
    fn test_usage() {
        let header = SessionHeader {
            version: SessionVersion(String::from("v1")),
            participants: BTreeSet::from([PeerId::from("a")]),
        };
        assert_eq!(header.version.as_str(), "v1");
    }
}
