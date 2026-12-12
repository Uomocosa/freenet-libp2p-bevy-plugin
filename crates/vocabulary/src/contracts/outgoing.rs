use serde::{Deserialize, Serialize};

use crate::{NetCommand, PeerId, ZoneName};

/// What the engine sends out to the network: a protocol command, a payload for
/// one peer, or a payload published into a joined or a specific zone.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Outgoing<Payload> {
    Net(NetCommand),
    Send { peer_id: PeerId, payload: Payload },
    PublishInJoinedZone { payload: Payload },
    PublishToSpecificZone { zone: ZoneName, payload: Payload },
}

#[cfg(test)]
mod tests {
    use crate::NetCommand;

    use super::Outgoing;

    #[test]
    fn test_usage() {
        let outgoing = Outgoing::<u8>::Net(NetCommand::MeasureHistoryStore);
        assert!(matches!(outgoing, Outgoing::Net(_)));
    }
}
