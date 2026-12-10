use crate::discovery;
use vocabulary;

#[must_use]
pub fn room_friend(peer: &str, name: &str) -> discovery::RoomFriend {
    discovery::RoomFriend {
        peer: vocabulary::PeerId::from(peer),
        name: vocabulary::Username::from(name),
    }
}

#[cfg(test)]
mod tests {
    use vocabulary;

    use super::room_friend;

    #[test]
    fn test_usage() {
        let friend = room_friend("alice", "Alice");
        assert_eq!(friend.peer, vocabulary::PeerId::from("alice"));
        assert_eq!(friend.name, vocabulary::Username::from("Alice"));
    }
}
