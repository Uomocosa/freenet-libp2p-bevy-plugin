use serde::{Deserialize, Serialize};

use crate::commit_reveal;
use crate::identity;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommitRevealMessage {
    Commit {
        from: identity::PeerId,
        commitment: commit_reveal::ShareCommitment,
    },
    Reveal {
        from: identity::PeerId,
        share: commit_reveal::SeedShare,
        nonce: commit_reveal::RevealNonce,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JointSeedOutput {
    SeedReady([u8; 32]),
    Rejected {
        from: identity::PeerId,
        reason: JointSeedRejectionReason,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JointSeedPhase {
    CollectingCommits,
    CollectingReveals,
    Done,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JointSeedRejectionReason {
    NonParticipant,
    DuplicateCommit,
    DuplicateReveal,
    RevealBeforeAllCommits,
    CommitmentMismatch,
}
