use atomic_delegate_macros::atomic_delegates;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::PeerAddr;
use crate::PeerId;

/// A network peer: its identity and the addresses it can be reached at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "bevy", derive(bevy_reflect::Reflect))]
pub struct Peer {
    pub id: PeerId,
    pub addrs: Vec<PeerAddr>,
}

/// An error while turning text into a peer.
#[derive(Error, Debug)]
pub enum PeerError {
    #[error("peer address is empty")]
    Empty,
    #[error("peer address is not a multiaddr")]
    InvalidMultiaddr(#[from] multiaddr::Error),
    #[error("peer address is missing a peer id")]
    MissingPeerId,
}

#[atomic_delegates]
impl TryFrom<&str> for Peer {
    type Error = PeerError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {}
}

#[cfg(test)]
mod tests {
    use super::Peer;
    use super::PeerError;
    use crate::PeerId;
    use crate::testing;

    #[test]
    fn test_usage() {
        let peer = Peer {
            id: PeerId::from("me"),
            addrs: Vec::new(),
        };
        assert_eq!(peer.id.as_str(), "me");
    }

    #[test]
    fn parses_a_multiaddr_ending_in_a_peer_id() {
        let text = testing::friend_addr();
        let peer = Peer::try_from(text.as_str()).expect("good address");
        assert_eq!(peer.addrs.len(), 1);
        assert!(peer.id.as_str().len() > 10);
    }

    #[test]
    fn rejects_bad_addresses() {
        assert!(matches!(Peer::try_from(""), Err(PeerError::Empty)));
        assert!(matches!(Peer::try_from("   "), Err(PeerError::Empty)));
        assert!(matches!(
            Peer::try_from("/ip4/127.0.0.1/tcp/4001"),
            Err(PeerError::MissingPeerId)
        ));
        assert!(matches!(
            Peer::try_from("not a multiaddr"),
            Err(PeerError::InvalidMultiaddr(_))
        ));
    }
}
