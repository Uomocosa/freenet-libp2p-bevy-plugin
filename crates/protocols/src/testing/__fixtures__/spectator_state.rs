use crate::spectator;
use vocabulary;

#[must_use]
pub fn spectator_state(
    zone: Option<&str>,
    phase: spectator::state_machine::SpectatePhase,
) -> spectator::state_machine::SpectatorState<u8, Vec<u8>> {
    let mut state = spectator::state_machine::SpectatorState::new(vocabulary::GameId::from("game"));
    state.zone = zone.map(vocabulary::ZoneName::from);
    state.phase = phase;
    state
}

#[cfg(test)]
mod tests {
    use crate::spectator;
    use vocabulary;

    use super::spectator_state;

    #[test]
    fn test_usage() {
        let state = spectator_state(Some("zone"), spectator::state_machine::SpectatePhase::Live);
        assert_eq!(state.game, vocabulary::GameId::from("game"));
        assert_eq!(state.zone, Some(vocabulary::ZoneName::from("zone")));
        assert_eq!(state.phase, spectator::state_machine::SpectatePhase::Live);
        assert_eq!(state.me, None);
    }
}
