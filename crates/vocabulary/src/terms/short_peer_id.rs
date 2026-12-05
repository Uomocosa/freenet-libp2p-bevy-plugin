use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::PeerId;

/// A shortened peer id for display.
#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct ShortPeerId(pub String);

#[atomic_delegates]
impl From<&PeerId> for ShortPeerId {
    fn from(id: &PeerId) -> Self {}
}
