use crate::replica_sync;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MemberSnapshotFetchState {
    pub members: Vec<vocabulary::PeerId>,
    pub asked_members: Vec<vocabulary::PeerId>,
    pub current_source: Option<vocabulary::PeerId>,
    pub requested_at: Option<replica_sync::ElapsedSinceAppStart>,
}

#[rustfmt::skip]
impl MemberSnapshotFetchState {
    #[must_use]
    pub fn has_asked(&self, peer: &vocabulary::PeerId) -> bool { self.asked_members.contains(peer) }
}

#[cfg(test)]
mod tests {
    use super::MemberSnapshotFetchState;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = MemberSnapshotFetchState::default();
        let peer = vocabulary::PeerId::from("a");
        assert!(!state.has_asked(&peer));
        state.asked_members.push(peer.clone());
        assert!(state.has_asked(&peer));
    }
}
