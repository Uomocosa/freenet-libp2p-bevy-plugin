use serde::{Deserialize, Serialize};

/// How a peer reached us: direct TCP, QUIC, or through a relay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ConnectionKind {
    Tcp,
    Quic,
    Relayed,
}

#[cfg(test)]
mod tests {
    use super::ConnectionKind;

    #[test]
    fn test_usage() {
        assert!(ConnectionKind::Tcp < ConnectionKind::Quic);
        assert!(ConnectionKind::Quic < ConnectionKind::Relayed);
    }
}
