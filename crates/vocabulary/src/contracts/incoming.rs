use serde::{Deserialize, Serialize};

use crate::{NetEvent, PeerId, ZoneName};

/// What arrives from the network: a protocol event, a payload from one peer, a
/// payload published in a zone, or an error the driver could not turn into an event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Incoming<Payload> {
    Net(NetEvent),
    Message {
        from: PeerId,
        payload: Payload,
    },
    ZoneMessage {
        zone: ZoneName,
        from: PeerId,
        payload: Payload,
    },
    Error(String),
}

#[cfg(test)]
mod tests {
    use super::Incoming;

    #[test]
    fn test_usage() {
        let incoming = Incoming::<u8>::Error("boom".to_string());
        assert!(matches!(incoming, Incoming::Error(_)));
    }
}
