pub use crate::{
    Author, GameId, Peer, PeerAddr, PeerId, SessionEntry, SessionHeader, SessionStatus,
    SessionVersion, Topic, UnixTime, Username, Zone, ZoneName,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let game_id = GameId::from("game");
        let peer_id = PeerId::from("peer");
        assert_eq!(game_id.as_str(), "game");
        assert_eq!(peer_id.as_str(), "peer");
    }
}
