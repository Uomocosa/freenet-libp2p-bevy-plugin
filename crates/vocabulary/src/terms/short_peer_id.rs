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

#[cfg(test)]
mod tests {
    use super::ShortPeerId;
    use crate::PeerId;

    #[test]
    fn test_usage() {
        assert!(!ShortPeerId::from(&PeerId::from("peer")).is_empty());
    }
}
