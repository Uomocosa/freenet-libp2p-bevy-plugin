use std::fmt;
use std::str::FromStr;

use atomic_delegate_macros::atomic_delegates;
use libp2p::Multiaddr;
use serde::{Deserialize, Serialize};

use crate::plugin;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransportMode {
    Tcp,
    Quic,
    Both,
    #[cfg(feature = "testing")]
    Memory,
}

impl FromStr for TransportMode {
    type Err = plugin::TransportModeParseError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.to_ascii_lowercase().as_str() {
            "tcp" => Ok(Self::Tcp),
            "quic" => Ok(Self::Quic),
            "both" => Ok(Self::Both),
            #[cfg(feature = "testing")]
            "memory" => Ok(Self::Memory),
            _ => Err(plugin::TransportModeParseError::UnknownTransportMode {
                raw: raw.to_owned(),
            }),
        }
    }
}

impl fmt::Display for TransportMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Tcp => "tcp",
            Self::Quic => "quic",
            Self::Both => "both",
            #[cfg(feature = "testing")]
            Self::Memory => "memory",
        };
        formatter.write_str(name)
    }
}

#[atomic_delegates]
impl TransportMode {
    pub fn matches_transport(self, addr: &Multiaddr) -> bool {}
}

#[cfg(test)]
mod tests {
    use super::TransportMode;
    use std::str::FromStr;

    #[test]
    fn test_usage() {
        assert_eq!(TransportMode::Tcp, TransportMode::Tcp);
    }

    #[test]
    fn from_str_accepts_every_clap_value_enum_spelling() {
        assert_eq!(
            TransportMode::from_str("tcp").expect("tcp"),
            TransportMode::Tcp
        );
        assert_eq!(
            TransportMode::from_str("quic").expect("quic"),
            TransportMode::Quic
        );
        assert_eq!(
            TransportMode::from_str("both").expect("both"),
            TransportMode::Both
        );
        #[cfg(feature = "testing")]
        assert_eq!(
            TransportMode::from_str("memory").expect("memory"),
            TransportMode::Memory
        );
    }

    #[test]
    fn from_str_rejects_unknown_spelling() {
        let error = TransportMode::from_str("udp").expect_err("udp must be rejected");
        assert_eq!(error.to_string(), "unknown transport mode `udp`");
    }
}
