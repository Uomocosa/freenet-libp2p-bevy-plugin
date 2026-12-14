use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JointSeedOutput {
    SeedReady([u8; 32]),
    Rejected {
        from: vocabulary::PeerId,
        reason: JointSeedRejectionReason,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JointSeedRejectionReason {
    NonParticipant,
    DuplicateCommit,
    DuplicateReveal,
    RevealBeforeAllCommits,
    CommitmentMismatch,
}
