use crate::discovery;
use crate::p2p;
use discovery::state_machine::{DiscoveryState, Output};
use vocabulary;

#[must_use]
pub fn collect_room_peers_from_lobby(state: &mut DiscoveryState) -> Vec<Output> {
    let Some(room) = &state.room else {
        return Vec::new();
    };
    let Some(record) = state.lobby.get(&room.name) else {
        return Vec::new();
    };
    let seeds: Vec<_> = record
        .members
        .iter()
        .filter(|(peer, room_member)| {
            **peer != state.me.id
                && !room_member.peer.addrs.is_empty()
                && room_member.membership != discovery::RoomMembership::Departed
        })
        .map(|(peer, room_member)| (peer.clone(), room_member.clone()))
        .collect();
    let mut outputs = Vec::new();
    for (peer, room_member) in seeds {
        outputs.push(Output::NetCommand(p2p::NetCommand::AddReachablePeer(
            vocabulary::Peer {
                id: peer.clone(),
                addrs: room_member.peer.addrs.clone(),
            },
        )));
        if room_member.membership != discovery::RoomMembership::Occupant {
            continue;
        }
        let newer = state
            .candidates
            .get(&peer)
            .is_none_or(|known| known.seen_at < room_member.updated_at);
        if newer {
            state.candidates.insert(
                peer,
                discovery::state_machine::Candidate {
                    addrs: room_member.peer.addrs,
                    seen_at: room_member.updated_at,
                },
            );
        }
    }
    outputs
}
#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::collect_room_peers_from_lobby;
    use crate::discovery;
    use crate::p2p;
    use crate::time;
    use discovery::state_machine::{DiscoveryState, Output};
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        let room = discovery::RoomName::from("r");
        state.room = Some(discovery::JoinedRoom {
            name: room.clone(),
            created_at: time::UnixTime::EPOCH,
            phase: discovery::JoinPhase::Ready,
            members: discovery::Members::new(),
            how_entered: discovery::HowRoomWasEntered::Created,
        });
        let in_room = discovery::RoomMember {
            peer: vocabulary::Peer {
                id: vocabulary::PeerId::from("me"),
                addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
            },
            updated_at: time::UnixTime::from_secs(5),
            display_name: None,
            membership: discovery::RoomMembership::Occupant,
        };
        let holder = discovery::RoomMember {
            peer: vocabulary::Peer {
                id: vocabulary::PeerId::from("holder"),
                addrs: vec![vocabulary::PeerAddr::from("/ip4/2")],
            },
            updated_at: time::UnixTime::from_secs(5),
            display_name: None,
            membership: discovery::RoomMembership::HistoryHolder,
        };
        let members = BTreeMap::from([
            (vocabulary::PeerId::from("me"), in_room.clone()),
            (vocabulary::PeerId::from("a"), in_room),
            (vocabulary::PeerId::from("holder"), holder),
        ]);
        state.lobby.insert(
            room,
            discovery::Room {
                room_size: discovery::RoomSize::DEFAULT,
                created_at: time::UnixTime::EPOCH,
                members,
            },
        );
        let outputs = collect_room_peers_from_lobby(&mut state);
        let seeded: Vec<_> = state.candidates.keys().cloned().collect();
        assert_eq!(seeded, vec![vocabulary::PeerId::from("a")]);
        assert_eq!(
            outputs,
            vec![
                Output::NetCommand(p2p::NetCommand::AddReachablePeer(vocabulary::Peer {
                    id: vocabulary::PeerId::from("a"),
                    addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
                })),
                Output::NetCommand(p2p::NetCommand::AddReachablePeer(vocabulary::Peer {
                    id: vocabulary::PeerId::from("holder"),
                    addrs: vec![vocabulary::PeerAddr::from("/ip4/2")],
                })),
            ]
        );
    }
}
