use crate::discovery;
use crate::testing;
use vocabulary;

#[must_use]
pub fn lobby_state(me: &str) -> discovery::state_machine::DiscoveryState {
    testing::DiscoveryStateBuilder::new(vocabulary::PeerId::from(me))
        .lobby_fetched()
        .build()
}

#[cfg(test)]
mod tests {
    use crate::discovery;
    use vocabulary;

    use super::lobby_state;

    #[test]
    fn test_usage() {
        let state = lobby_state("me");
        assert!(state.is_lobby_fetched);
        assert_eq!(state.me.id, vocabulary::PeerId::from("me"));
        assert_eq!(state.lobby, discovery::Lobby::default());
    }
}
