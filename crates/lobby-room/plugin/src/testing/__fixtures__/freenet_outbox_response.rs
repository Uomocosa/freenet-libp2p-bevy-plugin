use crate::discovery;
use crate::testing;

#[must_use]
pub fn freenet_outbox_response(
    key: &str,
    room: &str,
    peer: &str,
) -> testing::FreenetOutboxResponse {
    let lobby = testing::lobby_with(vec![(
        room,
        testing::room(
            discovery::RoomSize::DEFAULT,
            10,
            vec![testing::room_member(
                peer,
                None,
                discovery::RoomMembership::Occupant,
                &[],
            )],
        ),
    )]);
    testing::FreenetOutboxResponse {
        key: key.to_owned(),
        deltas: vec![testing::FreenetLobbyDelta {
            key: key.to_owned(),
            lobby,
        }],
    }
}

#[cfg(test)]
mod tests {
    use crate::discovery;

    use super::freenet_outbox_response;

    #[test]
    fn test_usage() {
        let response = freenet_outbox_response("token-a", "room-a", "peer-a");
        assert_eq!(response.key, "token-a");
        assert_eq!(response.deltas.len(), 1);
        assert_eq!(response.deltas[0].key, "token-a");
        assert!(
            response.deltas[0]
                .lobby
                .contains_key(&discovery::RoomName::from("room-a"))
        );
    }
}
