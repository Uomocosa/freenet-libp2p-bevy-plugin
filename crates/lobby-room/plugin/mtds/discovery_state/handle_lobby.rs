use crate::discovery;
use discovery::state_machine::{DiscoveryState, Output};
use vocabulary;

pub fn handle_lobby(
    state: &mut DiscoveryState,
    mut lobby: discovery::Lobby,
    now: vocabulary::UnixTime,
) -> Vec<Output> {
    state.record_lobby_heartbeats(&lobby, now);
    state.lease_limits.drop_members_whose_lease_lapsed(
        &mut lobby,
        &state.observed_lobby_heartbeats,
        now,
    );
    let delivered_rooms = lobby.len();
    let equals_state = lobby == state.lobby;
    let memberships: Vec<_> = lobby
        .iter()
        .map(|(room, record)| (room.as_str().to_string(), record.members.len()))
        .collect();
    tracing::debug!(
        target: "discovery",
        rooms = delivered_rooms,
        equals_state,
        ?memberships,
        "lobby sync: delivered lobby after lease filtering"
    );
    if equals_state {
        return Vec::new();
    }
    state.lobby = lobby;
    let mut outputs = state.collect_room_peers_from_lobby();
    outputs.extend(state.dial_candidates(now));
    state.align_room_created_at();
    outputs.extend(state.wait_for_contract_self_heal(now));
    outputs.push(Output::Notify(discovery::Event::LobbyUpdated));
    tracing::debug!(
        target: "discovery",
        rooms = delivered_rooms,
        effects = outputs.len(),
        "discovery lobby state updated"
    );
    outputs
}
#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use vocabulary;

    use super::handle_lobby;
    use crate::discovery;
    use discovery::state_machine::{DiscoveryState, Output};

    #[test]
    fn test_usage() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        state.room = Some(discovery::JoinedRoom {
            name: discovery::RoomName::from("r"),
            created_at: vocabulary::UnixTime::EPOCH,
            phase: discovery::JoinPhase::Ready,
            members: discovery::Members::new(),
            how_entered: discovery::HowRoomWasEntered::Created,
        });
        let mut members = BTreeMap::new();
        for peer in ["me", "a"] {
            members.insert(
                vocabulary::PeerId::from(peer),
                discovery::RoomMember {
                    peer: vocabulary::Peer {
                        id: vocabulary::PeerId::from(peer),
                        addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
                    },
                    updated_at: vocabulary::UnixTime::from_secs(3),
                    display_name: None,
                    membership: discovery::RoomMembership::Occupant,
                },
            );
        }
        let mut lobby = discovery::Lobby::default();
        lobby.insert(
            discovery::RoomName::from("r"),
            discovery::Room {
                room_size: discovery::RoomSize::DEFAULT,
                created_at: vocabulary::UnixTime::EPOCH,
                members,
            },
        );
        assert_eq!(
            handle_lobby(
                &mut state,
                lobby.clone(),
                vocabulary::UnixTime::from_secs(10)
            ),
            vec![
                Output::NetCommand(vocabulary::NetCommand::AddReachablePeer(vocabulary::Peer {
                    id: vocabulary::PeerId::from("a"),
                    addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
                })),
                Output::NetCommand(vocabulary::NetCommand::Dial(vocabulary::Peer {
                    id: vocabulary::PeerId::from("a"),
                    addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
                })),
                Output::Notify(discovery::Event::LobbyUpdated),
            ]
        );
        assert_eq!(state.candidates.len(), 1);
        assert_eq!(
            handle_lobby(&mut state, lobby, vocabulary::UnixTime::from_secs(10)),
            Vec::new()
        );
    }

    #[test]
    fn test_new_room_member_is_dialed_in_the_same_update() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        state.room = Some(discovery::JoinedRoom {
            name: discovery::RoomName::from("r"),
            created_at: vocabulary::UnixTime::EPOCH,
            phase: discovery::JoinPhase::Ready,
            members: discovery::Members::new(),
            how_entered: discovery::HowRoomWasEntered::Created,
        });
        let lobby_with = |peers: &[&str]| {
            let members = peers
                .iter()
                .map(|peer| {
                    (
                        vocabulary::PeerId::from(*peer),
                        discovery::RoomMember {
                            peer: vocabulary::Peer {
                                id: vocabulary::PeerId::from(*peer),
                                addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
                            },
                            updated_at: vocabulary::UnixTime::from_secs(3),
                            display_name: None,
                            membership: discovery::RoomMembership::Occupant,
                        },
                    )
                })
                .collect();
            let mut lobby = discovery::Lobby::default();
            lobby.insert(
                discovery::RoomName::from("r"),
                discovery::Room {
                    room_size: discovery::RoomSize::DEFAULT,
                    created_at: vocabulary::UnixTime::EPOCH,
                    members,
                },
            );
            lobby
        };
        let now = vocabulary::UnixTime::from_secs(10);
        handle_lobby(&mut state, lobby_with(&["me", "a"]), now);
        let outputs = handle_lobby(&mut state, lobby_with(&["me", "a", "b"]), now);
        let dialed: Vec<_> = outputs
            .iter()
            .filter_map(|output| match output {
                Output::NetCommand(vocabulary::NetCommand::Dial(peer)) => {
                    Some(peer.id.as_str().to_owned())
                }
                _ => None,
            })
            .collect();
        assert_eq!(dialed, vec!["b".to_owned()]);
    }
}
