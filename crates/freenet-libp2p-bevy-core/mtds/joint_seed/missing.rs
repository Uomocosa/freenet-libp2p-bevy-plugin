use crate::commit_reveal;
use crate::identity;

#[must_use]
pub fn missing(state: &commit_reveal::JointSeed) -> Vec<identity::PeerId> {
    state
        .participants
        .iter()
        .filter(|peer| match state.phase {
            commit_reveal::JointSeedPhase::CollectingCommits => {
                !state.commitments.contains_key(*peer)
            }
            commit_reveal::JointSeedPhase::CollectingReveals => !state.shares.contains_key(*peer),
            commit_reveal::JointSeedPhase::Done | commit_reveal::JointSeedPhase::Failed => false,
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::missing;
    use crate::commit_reveal;
    use crate::identity;

    #[test]
    fn test_usage() {
        let mut participants = BTreeSet::new();
        participants.insert(identity::PeerId::from("a"));
        participants.insert(identity::PeerId::from("b"));
        let state = commit_reveal::JointSeed::new(participants);
        let missing_peers = missing(&state);
        assert_eq!(missing_peers.len(), 2);
    }
}
