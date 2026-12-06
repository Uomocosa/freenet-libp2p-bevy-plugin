use derive_more::Deref;
use serde::{Deserialize, Serialize};

/// Identifier for a pending reply.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Deref,
)]
pub struct ReplyId(pub u64);

#[cfg(test)]
mod tests {
    use super::ReplyId;

    #[test]
    fn test_usage() {
        let reply_id = ReplyId(7);
        assert_eq!(*reply_id, 7);
    }
}
