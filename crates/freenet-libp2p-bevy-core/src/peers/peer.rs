use bevy::prelude::Component;
use derive_more::{Deref, From};

use vocabulary;

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref, From)]
pub struct Peer(pub vocabulary::PeerId);

#[rustfmt::skip]
impl PartialEq<vocabulary::PeerId> for Peer {
    fn eq(&self, other: &vocabulary::PeerId) -> bool {
        **self == *other
    }
}

#[cfg(test)]
mod tests {
    use super::Peer;
    use vocabulary;

    #[test]
    fn test_usage() {
        let peer = Peer::from(vocabulary::PeerId::from("alice"));
        assert_eq!(peer, vocabulary::PeerId::from("alice"));
        assert_ne!(peer, vocabulary::PeerId::from("bob"));
    }
}
