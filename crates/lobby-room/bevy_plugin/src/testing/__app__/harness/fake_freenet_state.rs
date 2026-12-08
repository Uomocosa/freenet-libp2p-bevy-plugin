use std::collections::HashMap;

#[derive(Debug)]
pub struct FakeFreenetState {
    pub(crate) merged_states: HashMap<String, Vec<u8>>,
    pub(crate) peer_keys: HashMap<String, String>,
    pub(crate) peers: Vec<(String, u16)>,
    pub(crate) paused: bool,
}

impl Default for FakeFreenetState {
    fn default() -> Self {
        Self::from_empty_lobby()
    }
}

impl FakeFreenetState {
    #[must_use]
    pub fn from_empty_lobby() -> Self {
        Self {
            merged_states: HashMap::new(),
            peer_keys: HashMap::new(),
            peers: Vec::new(),
            paused: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FakeFreenetState;

    #[test]
    fn test_usage() {
        let state = FakeFreenetState::from_empty_lobby();
        assert!(!state.paused);
        assert_eq!(state.peers, Vec::<(String, u16)>::new());
        assert!(state.merged_states.is_empty());
        assert!(state.peer_keys.is_empty());
    }
}
