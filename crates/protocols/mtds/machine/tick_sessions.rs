use crate::spectator;
use vocabulary;

pub fn tick_sessions<Op: Clone>(
    machine: &mut spectator::Machine<Op>,
    now: vocabulary::UnixTime,
) -> Vec<spectator::MachineOutput<Op, Vec<u8>>> {
    let slots: Vec<spectator::SpectateSlot> = machine.sessions.keys().copied().collect();
    let mut outputs = Vec::new();
    for slot in slots {
        outputs.extend(machine.update_session(
            slot,
            spectator::state_machine::SpectateInput::Tick,
            now,
        ));
    }
    outputs
}

#[cfg(test)]
mod tests {
    use super::tick_sessions;
    use crate::spectator;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut machine = spectator::Machine::<u8>::new(vocabulary::GameId::from("game"));
        assert_eq!(
            tick_sessions(&mut machine, vocabulary::UnixTime::EPOCH),
            Vec::new()
        );
    }
}
