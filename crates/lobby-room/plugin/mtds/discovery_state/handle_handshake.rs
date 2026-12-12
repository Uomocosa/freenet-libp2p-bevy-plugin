use crate::discovery;
use discovery::state_machine::{DiscoveryState, Handshake, Output};
use vocabulary;

pub fn handle_handshake(
    state: &mut DiscoveryState,
    from: &vocabulary::PeerId,
    data: &[u8],
    now: vocabulary::UnixTime,
) -> Vec<Output> {
    let Ok(handshake) = bincode::deserialize::<Handshake>(data) else {
        tracing::warn!(
            target: "discovery",
            from = %from.as_str(),
            bytes = data.len(),
            "discovery handshake decode failed"
        );
        return Vec::new();
    };
    let my_room = state.room.as_ref().map(|room| room.name.clone());
    if handshake.room.is_none() || handshake.room != my_room {
        return state.drop_member_who_left_room(from);
    }
    let mut peers = handshake.peers;
    peers.push(vocabulary::Peer {
        id: from.clone(),
        addrs: handshake.addrs.clone(),
    });
    state.add_candidates(peers, now);
    if !state.connected.contains(from) {
        return Vec::new();
    }
    let Some(room) = state.room.as_mut() else {
        return Vec::new();
    };
    let member = discovery::RoomMember {
        peer: vocabulary::Peer {
            id: from.clone(),
            addrs: handshake.addrs,
        },
        updated_at: now,
        display_name: Some(handshake.display_name),
        membership: discovery::RoomMembership::Occupant,
    };
    let added = room.members.insert(from.clone(), member).is_none();
    if !added {
        return Vec::new();
    }
    tracing::info!(
        target: "discovery",
        peer = %from.as_str(),
        room = %room.name.as_str(),
        members = room.members.len(),
        "discovery member joined"
    );
    let mut outputs = vec![Output::Notify(discovery::Event::RoomMembersUpdated)];
    outputs.extend(state.send_handshake(from));
    outputs
}
#[cfg(test)]
mod tests {
    use super::handle_handshake;
    use crate::discovery;
    use crate::testing;
    use discovery::state_machine::{Handshake, Output};
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = testing::ready_state("me", "r", None, Vec::new(), &[]);
        let peer = vocabulary::PeerId::from("a");
        state.connected.insert(peer.clone());
        let handshake = Handshake {
            room: Some(discovery::RoomName::from("r")),
            addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
            peers: vec![vocabulary::Peer {
                id: vocabulary::PeerId::from("b"),
                addrs: vec![vocabulary::PeerAddr::from("/ip4/2")],
            }],
            display_name: vocabulary::Username::from("a"),
        };
        let data = bincode::serialize(&handshake).unwrap_or_default();
        let outputs =
            handle_handshake(&mut state, &peer, &data, vocabulary::UnixTime::from_secs(1));
        assert_eq!(state.room.as_ref().map_or(0, |room| room.members.len()), 1);
        assert_eq!(state.candidates.len(), 2);
        assert!(matches!(
            outputs.as_slice(),
            [
                Output::Notify(discovery::Event::RoomMembersUpdated),
                Output::NetCommand(vocabulary::NetCommand::PeerExchange { .. }),
            ]
        ));
        let left = bincode::serialize(&Handshake::default()).unwrap_or_default();
        let _ = handle_handshake(&mut state, &peer, &left, vocabulary::UnixTime::from_secs(2));
        assert_eq!(state.room.as_ref().map_or(0, |room| room.members.len()), 0);
    }

    #[test]
    fn test_connected_before_known_becomes_member() {
        let mut state = testing::ready_state("me", "r", None, Vec::new(), &[]);
        let joiner = vocabulary::PeerId::from("joiner");
        state.connected.insert(joiner.clone());
        let handshake = Handshake {
            room: Some(discovery::RoomName::from("r")),
            addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
            peers: Vec::new(),
            display_name: vocabulary::Username::from("a"),
        };
        let data = bincode::serialize(&handshake).unwrap_or_default();
        let _ = handle_handshake(
            &mut state,
            &joiner,
            &data,
            vocabulary::UnixTime::from_secs(1),
        );
        let is_member = state
            .room
            .as_ref()
            .is_some_and(|room| room.members.contains_key(&joiner));
        assert!(is_member);
    }
}
