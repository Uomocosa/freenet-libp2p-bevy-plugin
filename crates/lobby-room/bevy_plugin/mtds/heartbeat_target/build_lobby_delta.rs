use std::collections::BTreeMap;

use crate::discovery;
use crate::time;
use vocabulary;

pub fn build_lobby_delta(
    target: &discovery::state_machine::HeartbeatTarget,
    me: &vocabulary::PeerId,
    room_size: discovery::RoomSize,
    now: time::UnixTime,
) -> discovery::Lobby {
    let room_member = discovery::RoomMember {
        peer: vocabulary::Peer {
            id: me.clone(),
            addrs: target.addrs.clone(),
        },
        updated_at: now,
        display_name: Some(target.display_name.clone()),
        membership: target.membership,
    };
    let members = BTreeMap::from([(me.clone(), room_member)]);
    discovery::Lobby::from([(
        target.room.clone(),
        discovery::Room {
            room_size,
            created_at: target.created_at,
            members,
        },
    )])
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::build_lobby_delta;
    use crate::discovery;
    use crate::time;
    use vocabulary;

    #[test]
    fn test_usage() {
        let target = discovery::state_machine::HeartbeatTarget {
            room: discovery::RoomName::from("room-a"),
            created_at: time::UnixTime::from_secs(10),
            addrs: vec![vocabulary::PeerAddr::from("/ip4/127.0.0.1/tcp/9000")],
            display_name: vocabulary::Username("alice".to_owned()),
            membership: discovery::RoomMembership::Occupant,
        };
        let me = vocabulary::PeerId::from("me");
        let lobby = build_lobby_delta(
            &target,
            &me,
            discovery::RoomSize::DEFAULT,
            time::UnixTime::from_secs(99),
        );
        let expected = discovery::Lobby::from([(
            discovery::RoomName::from("room-a"),
            discovery::Room {
                room_size: discovery::RoomSize::DEFAULT,
                created_at: time::UnixTime::from_secs(10),
                members: BTreeMap::from([(
                    vocabulary::PeerId::from("me"),
                    discovery::RoomMember {
                        peer: vocabulary::Peer {
                            id: vocabulary::PeerId::from("me"),
                            addrs: vec![vocabulary::PeerAddr::from("/ip4/127.0.0.1/tcp/9000")],
                        },
                        updated_at: time::UnixTime::from_secs(99),
                        display_name: Some(vocabulary::Username("alice".to_owned())),
                        membership: discovery::RoomMembership::Occupant,
                    },
                )]),
            },
        )]);
        assert_eq!(lobby, expected);
    }
}
