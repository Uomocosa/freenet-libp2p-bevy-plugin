use std::collections::BTreeSet;

use crate::PeerId;
use crate::SessionVersion;

/// The result of checking a session's replicated log against a local version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionStatus {
    NoHeaderYet,
    Ready {
        participants: BTreeSet<PeerId>,
    },
    VersionMismatch {
        theirs: SessionVersion,
        mine: SessionVersion,
    },
    MultipleHeaders,
    ActionBeforeHeader,
}

#[cfg(test)]
mod tests {
    use crate::SessionStatus;

    #[test]
    fn test_usage() {
        let status = SessionStatus::NoHeaderYet;
        assert_eq!(status, SessionStatus::NoHeaderYet);
    }
}
