use derive_more::Deref;
use serde::{Deserialize, Serialize};

use crate::commit_reveal;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Deref)]
pub struct ShareCommitment(pub [u8; 32]);

impl ShareCommitment {
    #[must_use]
    pub fn from_share(
        share: &commit_reveal::SeedShare,
        nonce: &commit_reveal::RevealNonce,
    ) -> Self {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&share[..]);
        hasher.update(&nonce[..]);
        let hash = hasher.finalize();
        Self(*hash.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use crate::commit_reveal;

    #[test]
    fn test_usage() {
        let share = commit_reveal::SeedShare([1_u8; 32]);
        let nonce = commit_reveal::RevealNonce([2_u8; 32]);
        let commitment = commit_reveal::ShareCommitment::from_share(&share, &nonce);
        let same = commit_reveal::ShareCommitment::from_share(&share, &nonce);
        let different = commit_reveal::ShareCommitment::from_share(
            &share,
            &commit_reveal::RevealNonce([3_u8; 32]),
        );
        assert_eq!(commitment, same);
        assert_ne!(commitment, different);
    }
}
