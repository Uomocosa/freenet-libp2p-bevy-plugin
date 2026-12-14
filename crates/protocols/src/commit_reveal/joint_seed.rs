use std::collections::{BTreeMap, BTreeSet};

use atomic_delegate_macros::atomic_delegates;

use crate::commit_reveal;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JointSeed {
    pub(crate) participants: BTreeSet<vocabulary::PeerId>,
    pub(crate) phase: JointSeedPhase,
    pub(crate) commitments: BTreeMap<vocabulary::PeerId, commit_reveal::ShareCommitment>,
    pub(crate) shares: BTreeMap<vocabulary::PeerId, commit_reveal::SeedShare>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JointSeedPhase {
    CollectingCommits,
    CollectingReveals,
    Done,
    Failed,
}

impl JointSeed {
    #[must_use]
    pub const fn new(participants: BTreeSet<vocabulary::PeerId>) -> Self {
        Self {
            participants,
            phase: JointSeedPhase::CollectingCommits,
            commitments: BTreeMap::new(),
            shares: BTreeMap::new(),
        }
    }
}

#[atomic_delegates]
impl JointSeed {
    #[must_use]
    pub fn missing(&self) -> Vec<vocabulary::PeerId> {}

    pub fn update(
        &mut self,
        message: commit_reveal::Disclosure,
    ) -> Vec<commit_reveal::JointSeedOutput> {
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::JointSeed;
    use crate::commit_reveal;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut participants = BTreeSet::new();
        participants.insert(vocabulary::PeerId::from("a"));
        let mut state = JointSeed::new(participants);
        let outputs = state.update(commit_reveal::Disclosure::Commit {
            from: vocabulary::PeerId::from("b"),
            commitment: commit_reveal::ShareCommitment::from_share(
                &commit_reveal::SeedShare([1_u8; 32]),
                &commit_reveal::RevealNonce([2_u8; 32]),
            ),
        });
        assert_eq!(state.missing().len(), 1);
        assert_eq!(outputs.len(), 1);
    }
}
