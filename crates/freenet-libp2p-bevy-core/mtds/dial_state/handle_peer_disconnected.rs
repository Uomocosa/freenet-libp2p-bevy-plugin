use crate::direct_dial;
use crate::time;
use vocabulary;

pub fn handle_peer_disconnected(
    state: &mut direct_dial::state_machine::DialState,
    id: &vocabulary::PeerId,
    now: time::UnixTime,
) -> Vec<direct_dial::state_machine::Output> {
    state.connected.remove(id);
    state.dial_in_flight.remove(id);
    let current = state
        .entries
        .iter()
        .find(|entry| entry.peer.id == *id)
        .map(|entry| (entry.kind, entry.failed_attempts));
    if let Some((kind, failed_attempts)) = current {
        let wait = state.backoff_for(kind, failed_attempts);
        if let Some(entry) = state.entries.iter_mut().find(|entry| entry.peer.id == *id) {
            entry.next_attempt = time::Deadline::from_now_plus(now, wait);
        }
    }
    Vec::new()
}
#[cfg(test)]
mod tests {
    use super::handle_peer_disconnected;
    use crate::direct_dial;
    use crate::time;
    use vocabulary;

    #[test]
    fn test_usage() {
        let now = time::UnixTime::from_secs(5);
        let mut state = direct_dial::state_machine::DialState::default();
        let _ = state.handle_peer_connected(&vocabulary::PeerId::from("alice"));
        let outputs = handle_peer_disconnected(&mut state, &vocabulary::PeerId::from("alice"), now);
        assert_eq!(outputs, Vec::new());
        assert!(!state.connected.contains(&vocabulary::PeerId::from("alice")));
    }
}
