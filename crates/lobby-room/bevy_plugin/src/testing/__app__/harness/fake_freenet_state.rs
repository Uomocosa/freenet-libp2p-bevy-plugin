use crate::discovery;

#[derive(Debug)]
pub struct FakeFreenetState {
    pub(crate) merged_state: Vec<u8>,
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
        let merged_state = bincode::serialize(&discovery::Lobby::default()).unwrap_or_default();
        Self {
            merged_state,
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
    }
}
