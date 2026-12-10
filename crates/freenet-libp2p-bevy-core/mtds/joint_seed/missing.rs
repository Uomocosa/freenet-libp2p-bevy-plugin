use crate::commit_reveal;
use vocabulary;

#[must_use]
pub fn missing(state: &commit_reveal::JointSeed) -> Vec<vocabulary::PeerId> {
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
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut participants = BTreeSet::new();
        participants.insert(vocabulary::PeerId::from("a"));
        participants.insert(vocabulary::PeerId::from("b"));
        let state = commit_reveal::JointSeed::new(participants);
        let missing_peers = missing(&state);
        assert_eq!(missing_peers.len(), 2);
    }
}
