use derive_more::Deref;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Deref)]
pub struct SeedShare(pub [u8; 32]);

impl From<&mut dyn rand_core::RngCore> for SeedShare {
    fn from(rng: &mut dyn rand_core::RngCore) -> Self {
        let mut bytes = [0_u8; 32];
        rng.fill_bytes(&mut bytes);
        Self(bytes)
    }
}
