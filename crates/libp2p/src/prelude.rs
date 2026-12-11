pub use leyline_protocols::prelude::*;

pub use crate::plugin::{MdnsMode, P2PPlugin, SavedKeypair, TransportMode};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let transport = TransportMode::Tcp;
        let mdns = MdnsMode::Disabled;
        assert_eq!(transport, TransportMode::Tcp);
        assert_eq!(mdns, MdnsMode::Disabled);
    }
}
