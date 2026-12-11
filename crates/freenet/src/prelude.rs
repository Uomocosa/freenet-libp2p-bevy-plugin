pub use crate::{Client, ClientError, DeployPolicy, FreenetPeer, FreenetPeerId, NodeStatus};

#[cfg(feature = "embedded-node")]
pub use crate::{EmbeddedNode, Gateway, NodeDir, NodeError};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let peer_id = FreenetPeerId::from("peer");
        let policy = DeployPolicy::default();
        assert_eq!(peer_id.as_str(), "peer");
        assert_eq!(policy, DeployPolicy::FetchOrDeploy);
    }
}
