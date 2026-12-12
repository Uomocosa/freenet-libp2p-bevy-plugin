use std::time::Duration;

use crate::spectator;
use vocabulary;

#[must_use]
pub fn spectating_state(
    me: Option<&str>,
    started_at: vocabulary::UnixTime,
    lease_interval: Duration,
) -> spectator::state_machine::SpectatorState<u8, Vec<u8>> {
    let mut state = spectator::state_machine::SpectatorState::new(vocabulary::GameId::from("game"));
    state.me = me.map(vocabulary::PeerId::from);
    state.start_spectating(
        &vocabulary::ZoneName::from("zone"),
        vocabulary::HistoryKeyPrefix::from("prefix"),
        started_at,
        lease_interval,
    );
    state
}

#[cfg(test)]
mod tests {
    use crate::spectator;
    use vocabulary;

    use super::spectating_state;

    #[test]
    fn test_usage() {
        let state = spectating_state(
            Some("me"),
            vocabulary::UnixTime::from_secs(10),
            std::time::Duration::from_secs(1),
        );
        assert_eq!(state.me, Some(vocabulary::PeerId::from("me")));
        assert_eq!(state.zone, Some(vocabulary::ZoneName::from("zone")));
        assert_eq!(
            state.history_prefix,
            Some(vocabulary::HistoryKeyPrefix::from("prefix"))
        );
        assert_eq!(
            state.phase,
            spectator::state_machine::SpectatePhase::FetchingSnapshot
        );
    }
}
