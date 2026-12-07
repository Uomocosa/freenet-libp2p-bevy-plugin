use atomic_delegate_macros::atomic_delegates;
use serde::{Deserialize, Serialize};

/// How a peer reached us: direct TCP, QUIC, or through a relay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ConnectionKind {
    Tcp,
    Quic,
    Relayed,
}

#[atomic_delegates]
impl ConnectionKind {
    pub fn is_hole_punched(kinds: &[Self]) -> bool {}
    pub fn render_history(kinds: &[Self]) -> String {}
}

#[cfg(test)]
mod tests {
    use super::ConnectionKind;

    #[test]
    fn test_usage() {
        assert!(ConnectionKind::Tcp < ConnectionKind::Quic);
        assert!(ConnectionKind::is_hole_punched(&[
            ConnectionKind::Relayed,
            ConnectionKind::Tcp
        ]));
        assert_eq!(
            ConnectionKind::render_history(&[ConnectionKind::Tcp]),
            "Tcp".to_string()
        );
    }
}
