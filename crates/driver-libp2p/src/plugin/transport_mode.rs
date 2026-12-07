use atomic_delegate_macros::atomic_delegates;
use clap::ValueEnum;
use libp2p::Multiaddr;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
pub enum TransportMode {
    Tcp,
    Quic,
    Both,
    #[cfg(feature = "testing")]
    Memory,
}

#[atomic_delegates]
impl TransportMode {
    pub fn matches_transport(self, addr: &Multiaddr) -> bool {}
}

#[cfg(test)]
mod tests {
    use super::TransportMode;

    #[test]
    fn test_usage() {
        assert_eq!(TransportMode::Tcp, TransportMode::Tcp);
    }
}
