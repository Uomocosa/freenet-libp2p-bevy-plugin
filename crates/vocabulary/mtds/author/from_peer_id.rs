use crate::Author;
use crate::PeerId;

#[must_use]
pub fn from_peer_id(id: &PeerId) -> Author {
    let hash = blake3::hash(id.as_str().as_bytes());
    let mut bytes = hash.as_bytes().iter().copied();
    let high = bytes.next().unwrap_or(0);
    let low = bytes.next().unwrap_or(0);
    Author(u16::from_be_bytes([high, low]))
}

#[cfg(test)]
mod tests {
    use super::from_peer_id;
    use crate::PeerId;

    #[test]
    fn test_usage() {
        let author = from_peer_id(&PeerId::from("peer-a"));
        assert_eq!(author, from_peer_id(&PeerId::from("peer-a")));
        assert_ne!(author, from_peer_id(&PeerId::from("peer-b")));
    }
}
