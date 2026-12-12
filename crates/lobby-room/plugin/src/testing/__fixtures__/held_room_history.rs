use crate::discovery;
use vocabulary;

#[must_use]
pub const fn held_room_history(
    created_at: u64,
    left_at: u64,
) -> discovery::state_machine::HeldRoomHistory {
    discovery::state_machine::HeldRoomHistory {
        created_at: vocabulary::UnixTime::from_secs(created_at),
        left_at: vocabulary::UnixTime::from_secs(left_at),
    }
}

#[cfg(test)]
mod tests {

    use super::held_room_history;
    use vocabulary;

    #[test]
    fn test_usage() {
        let history = held_room_history(10, 20);
        assert_eq!(history.created_at, vocabulary::UnixTime::from_secs(10));
        assert_eq!(history.left_at, vocabulary::UnixTime::from_secs(20));
    }
}
