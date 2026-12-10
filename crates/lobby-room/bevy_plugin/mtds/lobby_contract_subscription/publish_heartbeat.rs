use freenet_stdlib::client_api::{ClientRequest, ContractRequest};
use freenet_stdlib::prelude::{StateDelta, UpdateData};

use crate::discovery;

pub fn publish_heartbeat(
    state: &discovery::LobbyContractSubscription,
    lobby: &discovery::Lobby,
) -> Result<(), discovery::Error> {
    let request = ContractRequest::Update {
        key: state.key,
        data: UpdateData::Delta(StateDelta::from(bincode::serialize(lobby)?)),
    };
    state.client.send(&ClientRequest::ContractOp(request))?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::publish_heartbeat;
    use crate::time;
    use crate::{discovery, testing};
    use vocabulary;

    #[test]
    fn test_usage() {
        let (write, mut write_rx) = tokio::sync::mpsc::unbounded_channel();
        let (read_tx, read) = tokio::sync::mpsc::unbounded_channel();
        drop(read_tx);
        let subscription = testing::lobby_subscription(write, read);
        let lobby = discovery::Lobby::from([(
            discovery::RoomName::from("room-a"),
            discovery::Room {
                room_size: discovery::RoomSize::DEFAULT,
                created_at: time::UnixTime::EPOCH,
                members: std::collections::BTreeMap::from([(
                    vocabulary::PeerId::from("me"),
                    testing::room_member("me", None, discovery::RoomMembership::Occupant, &[]),
                )]),
            },
        )]);
        assert!(publish_heartbeat(&subscription, &lobby).is_ok());
        assert!(write_rx.try_recv().is_ok());
    }
}
