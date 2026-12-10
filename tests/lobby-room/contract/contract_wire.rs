use std::collections::BTreeMap;

use freenet_libp2p_bevy_plugin::lobby_room::discovery;
use freenet_libp2p_bevy_plugin::time;
use freenet_libp2p_bevy_plugin::vocabulary;

// needed helper: one lobby with a named and an unnamed member, as the plugin writes it
fn plugin_lobby() -> discovery::Lobby {
    let mut members = BTreeMap::new();
    for (peer, name) in [("alice-peer", Some("alice")), ("bob-peer", None)] {
        members.insert(
            vocabulary::PeerId::from(peer),
            discovery::RoomMember {
                peer: vocabulary::Peer {
                    id: vocabulary::PeerId::from(peer),
                    addrs: vec![vocabulary::PeerAddr::from("/ip4/127.0.0.1/tcp/1")],
                },
                updated_at: time::UnixTime::from_secs(7),
                display_name: name.map(vocabulary::Username::from),
                membership: discovery::RoomMembership::Occupant,
            },
        );
    }
    discovery::Lobby::from([(
        discovery::RoomName::from("room-a"),
        discovery::Room {
            room_size: discovery::RoomSize::DEFAULT,
            created_at: time::UnixTime::from_secs(7),
            members,
        },
    )])
}

#[test]
fn test_usage() {
    let plugin = plugin_lobby();
    let bytes = bincode::serialize(&plugin).unwrap_or_default();
    let contract: lobby_room_contract::Lobby = bincode::deserialize(&bytes).unwrap_or_default();
    let room = contract.get(&lobby_room_contract::RoomName::from("room-a"));
    let alice = room.and_then(|room| {
        room.members
            .get(&lobby_room_contract::PeerId::from("alice-peer"))
    });
    assert_eq!(
        alice
            .and_then(|room_member| room_member.display_name.as_ref())
            .map(|name| name.as_str()),
        Some("alice")
    );
    let back = bincode::serialize(&contract).unwrap_or_default();
    let round_trip: discovery::Lobby = bincode::deserialize(&back).unwrap_or_default();
    assert_eq!(round_trip, plugin);
}
