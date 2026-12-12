use crate::discovery;
use crate::spectator;
use crate::testing;
use vocabulary;

#[must_use]
pub fn spectate_start(
    slot: spectator::SpectateSlot,
    room: &str,
    created_at: u64,
) -> spectator::SpectateCommand {
    let room = discovery::RoomName::from(room);
    spectator::SpectateCommand::Start {
        slot,
        zone: (*room).clone(),
        history_prefix: vocabulary::HistoryKeyPrefix::new(
            &testing::peek_game(),
            &room,
            vocabulary::UnixTime::from_secs(created_at),
        ),
    }
}

#[cfg(test)]
mod tests {
    use crate::discovery;
    use crate::spectator;
    use crate::testing;
    use vocabulary;

    use super::spectate_start;

    #[test]
    fn test_usage() {
        let command = spectate_start(spectator::SpectateSlot::Preview, "alpha", 10);
        assert_eq!(
            command,
            spectator::SpectateCommand::Start {
                slot: spectator::SpectateSlot::Preview,
                zone: vocabulary::ZoneName::from("alpha"),
                history_prefix: vocabulary::HistoryKeyPrefix::new(
                    &testing::peek_game(),
                    &discovery::RoomName::from("alpha"),
                    vocabulary::UnixTime::from_secs(10),
                ),
            }
        );
    }
}
