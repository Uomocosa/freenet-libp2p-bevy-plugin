use crate::identity;
use crate::replica_sync;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MemberSnapshotFetchState {
    pub members: Vec<identity::PeerId>,
    pub asked_members: Vec<identity::PeerId>,
    pub current_source: Option<identity::PeerId>,
    pub requested_at: Option<replica_sync::ElapsedSinceAppStart>,
}

#[rustfmt::skip]
impl MemberSnapshotFetchState {
    #[must_use]
    pub fn has_asked(&self, peer: &identity::PeerId) -> bool { self.asked_members.contains(peer) }
}

#[cfg(test)]
mod tests {
    use super::MemberSnapshotFetchState;
    use crate::identity;

    #[test]
    fn test_usage() {
        let mut state = MemberSnapshotFetchState::default();
        let peer = identity::PeerId::from("a");
        assert!(!state.has_asked(&peer));
        state.asked_members.push(peer.clone());
        assert!(state.has_asked(&peer));
    }
}
