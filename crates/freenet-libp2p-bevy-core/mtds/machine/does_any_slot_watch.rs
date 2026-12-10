use crate::spectator;
use vocabulary;

pub fn does_any_slot_watch<Op: Clone>(
    machine: &spectator::Machine<Op>,
    zone: &vocabulary::ZoneName,
) -> bool {
    machine
        .sessions
        .values()
        .any(|session| session.zone.as_ref() == Some(zone))
}

#[cfg(test)]
mod tests {
    use super::does_any_slot_watch;
    use crate::p2p;
    use crate::spectator;
    use crate::time;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut machine = spectator::Machine::<u8>::new(vocabulary::GameId::from("game"));
        assert!(!does_any_slot_watch(
            &machine,
            &vocabulary::ZoneName::from("shared")
        ));
        let mut session =
            spectator::state_machine::SpectatorState::new(vocabulary::GameId::from("game"));
        session.start_spectating(
            &vocabulary::ZoneName::from("shared"),
            p2p::HistoryKeyPrefix::from("prefix"),
            time::UnixTime::EPOCH,
            spectator::state_machine::MIN_LEASE_INTERVAL,
        );
        machine
            .sessions
            .insert(spectator::SpectateSlot::Preview, session);
        assert!(does_any_slot_watch(
            &machine,
            &vocabulary::ZoneName::from("shared")
        ));
    }
}
