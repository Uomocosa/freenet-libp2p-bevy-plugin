use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use serde::{Deserialize, Serialize};

use crate::PeerId;

/// The compact 16-bit id of the peer that wrote an op, derived from its `PeerId`; used to order
/// ops that carry the same lamport.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Deref,
)]
pub struct Author(pub u16);

#[atomic_delegates]
impl From<&PeerId> for Author {
    fn from(id: &PeerId) -> Self {}
}
