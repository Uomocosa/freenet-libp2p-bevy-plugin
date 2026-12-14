use serde::{Deserialize, Serialize};

use crate::commit_reveal;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Disclosure {
    Commit {
        from: vocabulary::PeerId,
        commitment: commit_reveal::ShareCommitment,
    },
    Reveal {
        from: vocabulary::PeerId,
        share: commit_reveal::SeedShare,
        nonce: commit_reveal::RevealNonce,
    },
}
