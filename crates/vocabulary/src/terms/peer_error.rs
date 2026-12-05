use thiserror::Error;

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
