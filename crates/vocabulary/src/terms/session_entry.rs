use serde::{Deserialize, Serialize};

use crate::SessionHeader;

/// One entry in a session's replicated log: its header or a game action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionEntry<A> {
    Header(SessionHeader),
    Action(A),
}

#[cfg(test)]
mod tests {
    use crate::SessionEntry;

    #[test]
    fn test_usage() {
        let entry: SessionEntry<u32> = SessionEntry::Action(7);
        assert_eq!(entry, SessionEntry::Action(7));
    }
}
