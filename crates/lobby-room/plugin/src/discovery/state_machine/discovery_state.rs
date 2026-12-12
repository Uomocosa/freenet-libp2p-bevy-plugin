use std::time::Duration;

use crate::discovery;
use crate::p2p;
use bevy::prelude::Resource;
use discovery::state_machine::{Handshake, HeartbeatTarget, Input, ObservedLobbyHeartbeat, Output};
use std::collections::{BTreeMap, BTreeSet};
use vocabulary;

use atomic_delegate_macros::{atomic_delegate, atomic_delegates};

#[derive(Resource)]
pub struct DiscoveryState {
    pub me: vocabulary::Peer,
    pub lobby: discovery::Lobby,
    pub room: Option<discovery::JoinedRoom>,
    pub connected: BTreeSet<vocabulary::PeerId>,
    pub candidates: BTreeMap<vocabulary::PeerId, discovery::state_machine::Candidate>,
    pub redial_after: BTreeMap<vocabulary::PeerId, vocabulary::Deadline>,
    pub next_handshake: vocabulary::Deadline,
    pub freenet_peers: Vec<leyline_freenet::FreenetPeer>,
    pub is_lobby_fetched: bool,
    pub display_name: vocabulary::Username,
    pub game: vocabulary::GameId,
    pub held_rooms: BTreeMap<discovery::RoomName, discovery::state_machine::HeldRoomHistory>,
    pub evicted_rooms: BTreeMap<discovery::RoomName, vocabulary::UnixTime>,
    pub history_size_limits: discovery::HistorySizeLimits,
    pub lease_limits: discovery::LobbyLeaseLimits,
    pub observed_lobby_heartbeats:
        BTreeMap<(discovery::RoomName, vocabulary::PeerId), ObservedLobbyHeartbeat>,
    pub is_quitting: bool,
}

impl DiscoveryState {
    #[must_use]
    pub fn from_ready_peer(ready: vocabulary::Peer, config: &discovery::Config) -> Self {
        let mut state = Self::new(vocabulary::Peer {
            addrs: vocabulary::PeerAddr::dialable(ready.addrs),
            id: ready.id,
        });
        state.apply_config(config);
        state
    }
    #[must_use]
    pub fn new(me: vocabulary::Peer) -> Self {
        let lease = discovery::HolderHeartbeatIntervals::default();
        Self {
            me,
            lobby: discovery::Lobby(BTreeMap::new()),
            room: None,
            connected: BTreeSet::new(),
            candidates: BTreeMap::new(),
            redial_after: BTreeMap::new(),
            next_handshake: vocabulary::Deadline::at(vocabulary::UnixTime::EPOCH),
            freenet_peers: Vec::new(),
            is_lobby_fetched: false,
            display_name: vocabulary::Username(String::new()),
            game: discovery::Config::default().game,
            held_rooms: BTreeMap::new(),
            evicted_rooms: BTreeMap::new(),
            history_size_limits: discovery::HistorySizeLimits::default(),
            lease_limits: discovery::LobbyLeaseLimits {
                lease_ttl: lease.ttl,
                remote_clock_skew_margin: lease.remote_clock_skew_margin,
            },
            observed_lobby_heartbeats: BTreeMap::new(),
            is_quitting: false,
        }
    }
}

impl lele_bevy_state_machine::traits::StateMachine for DiscoveryState {
    type Input = Input;
    type Output = Output;
    type Now = vocabulary::UnixTime;
    #[atomic_delegate(DiscoveryState, StateMachine)]
    fn update(&mut self, input: Self::Input, now: Self::Now) -> Vec<Self::Output> {}
}

#[rustfmt::skip]
impl lele_bevy_state_machine::traits::PeriodicStateMachine for DiscoveryState {
    const TICK_INTERVAL: Duration = discovery::TICK;
    fn tick(&mut self, now: Self::Now) -> Vec<Self::Output> { Self::tick(self, now) }
}

#[atomic_delegates]
impl DiscoveryState {
    pub fn add_candidates(
        &mut self,
        peers: impl IntoIterator<Item = vocabulary::Peer>,
        now: vocabulary::UnixTime,
    ) {
    }
    pub fn align_room_created_at(&mut self) {}
    pub fn broadcast_handshake(&self) -> Vec<Output> {}
    pub fn collect_room_peers_from_lobby(&mut self) -> Vec<Output> {}
    pub fn dial_candidates(&mut self, now: vocabulary::UnixTime) -> Vec<Output> {}
    pub fn drop_expired_candidates(&mut self, now: vocabulary::UnixTime) {}
    pub fn drop_lobby_members_whose_lease_lapsed(
        &mut self,
        now: vocabulary::UnixTime,
    ) -> Vec<Output> {
    }
    pub fn drop_member_who_left_room(&mut self, peer: &vocabulary::PeerId) -> Vec<Output> {}
    pub fn drop_members_past_grace(&mut self, now: vocabulary::UnixTime) -> Vec<Output> {}
    pub fn evict_held_rooms_over_history_limit(
        &mut self,
        bytes_by_prefix: &BTreeMap<vocabulary::HistoryKeyPrefix, vocabulary::HistoryByteCount>,
    ) -> Vec<Output> {
    }
    pub fn handle_handshake(
        &mut self,
        from: &vocabulary::PeerId,
        data: &[u8],
        now: vocabulary::UnixTime,
    ) -> Vec<Output> {
    }
    pub fn handle_lobby(
        &mut self,
        lobby: discovery::Lobby,
        now: vocabulary::UnixTime,
    ) -> Vec<Output> {
    }
    pub fn handshake(&self) -> Handshake {}
    pub fn heartbeat_targets(&self) -> Vec<HeartbeatTarget> {}
    pub fn join(
        &mut self,
        room: discovery::RoomName,
        how_entered: discovery::HowRoomWasEntered,
        now: vocabulary::UnixTime,
    ) -> Vec<Output> {
    }
    pub fn leave(&mut self, now: vocabulary::UnixTime) -> Vec<Output> {}
    pub fn lobby_rows(&self, friend_ids: &[vocabulary::PeerId]) -> Vec<discovery::LobbyRow> {}
    pub fn room_friend_names(
        &self,
        friend_ids: &[vocabulary::PeerId],
    ) -> BTreeMap<discovery::RoomName, Vec<vocabulary::Username>> {
    }
    pub fn room_friends(
        &self,
        room: &discovery::RoomName,
        friend_ids: &[vocabulary::PeerId],
    ) -> Vec<discovery::RoomFriend> {
    }
    pub fn oldest_held_rooms_to_evict_until_history_limits_hold(
        &self,
        history_bytes_by_held_room: &BTreeMap<discovery::RoomName, vocabulary::HistoryByteCount>,
        current_room_history_bytes: vocabulary::HistoryByteCount,
    ) -> Vec<discovery::RoomName> {
    }
    pub fn occupants(&self) -> Vec<vocabulary::PeerId> {}
    pub fn record_lobby_heartbeats(&mut self, lobby: &discovery::Lobby, now: vocabulary::UnixTime) {
    }
    pub fn room_roster(&self, is_swarm_ready: bool) -> discovery::RoomRoster {}
    pub fn send_handshake(&self, peer: &vocabulary::PeerId) -> Vec<Output> {}
    pub fn tick(&mut self, now: vocabulary::UnixTime) -> Vec<Output> {}
    pub fn wait_for_contract_self_heal(&mut self, now: vocabulary::UnixTime) -> Vec<Output> {}
    pub fn watch(&mut self, room: discovery::RoomName, now: vocabulary::UnixTime) -> Vec<Output> {}
}

impl DiscoveryState {
    #[must_use]
    pub fn peer_connection_status(&self, peer: &vocabulary::PeerId) -> p2p::PeerConnectionStatus {
        if self.connected.contains(peer) {
            p2p::PeerConnectionStatus::Connected
        } else {
            p2p::PeerConnectionStatus::NotConnected
        }
    }

    pub fn connected_members(&self) -> impl Iterator<Item = &vocabulary::PeerId> {
        let room = self.room.as_ref();
        self.connected
            .iter()
            .filter(move |peer| room.is_some_and(|room| room.members.contains_key(*peer)))
    }

    pub fn handle_command(
        &mut self,
        command: discovery::Command,
        now: vocabulary::UnixTime,
    ) -> Vec<Output> {
        let (room, how_entered) = match command {
            discovery::Command::Create(room) => (room, discovery::HowRoomWasEntered::Created),
            discovery::Command::Join(room) => (room, discovery::HowRoomWasEntered::Joined),
            discovery::Command::Leave => return self.leave(now),
            discovery::Command::Quit => return self.quit(now),
            discovery::Command::Watch(room) => return self.watch(room, now),
        };
        if room.as_str().trim().is_empty() {
            tracing::error!(target: "discovery", "discovery rejected: empty room name");
            Vec::new()
        } else {
            self.join(room, how_entered, now)
        }
    }
    pub fn handle_net_event(
        &mut self,
        event: vocabulary::NetEvent,
        now: vocabulary::UnixTime,
    ) -> Vec<Output> {
        let mut outputs = match event {
            vocabulary::NetEvent::PeerConnected(peer) => {
                self.connected.insert(peer.clone());
                self.send_handshake(&peer)
            }
            vocabulary::NetEvent::PeerDisconnected(peer) => {
                self.connected.remove(&peer);
                self.refresh_grace(&peer, now)
            }
            vocabulary::NetEvent::PeerExchange { from, data } => {
                self.handle_handshake(&from, &data, now)
            }
            vocabulary::NetEvent::HistoryRecordStored { .. } => {
                return vec![Output::NetCommand(
                    vocabulary::NetCommand::MeasureHistoryStore,
                )];
            }
            vocabulary::NetEvent::HistoryStoreMeasured { bytes_by_prefix } => {
                return self.evict_held_rooms_over_history_limit(&bytes_by_prefix);
            }
            _ => return Vec::new(),
        };
        outputs.extend(self.dial_candidates(now));
        outputs
    }
    pub(crate) fn quit(&mut self, now: vocabulary::UnixTime) -> Vec<Output> {
        let outputs = self.leave(now);
        self.is_quitting = true;
        outputs
    }
    pub(crate) fn refresh_grace(
        &mut self,
        peer: &vocabulary::PeerId,
        now: vocabulary::UnixTime,
    ) -> Vec<Output> {
        let Some(member) = self
            .room
            .as_mut()
            .and_then(|room| room.members.get_mut(peer))
        else {
            return Vec::new();
        };
        member.updated_at = now;
        vec![Output::Notify(discovery::Event::RoomMembersUpdated)]
    }
}

#[atomic_delegates]
impl DiscoveryState {
    pub(crate) fn apply_config(&mut self, config: &discovery::Config) {}
    pub(crate) fn desired_membership(
        state: &Self,
        room_entity_by_name: &BTreeMap<discovery::RoomName, bevy::prelude::Entity>,
    ) -> (
        BTreeMap<vocabulary::PeerId, bevy::prelude::Entity>,
        BTreeMap<vocabulary::PeerId, BTreeSet<bevy::prelude::Entity>>,
    ) {
    }
    pub(crate) fn desired_rooms(state: &Self) -> BTreeSet<discovery::RoomName> {}
    pub(crate) fn room_prefix_and_lobby_status(
        state: Option<&Self>,
        game: &vocabulary::GameId,
        room_name: &discovery::RoomName,
    ) -> (vocabulary::HistoryKeyPrefix, vocabulary::ZoneLiveness) {
    }
}

#[cfg(test)]
mod tests {

    use super::DiscoveryState;
    use crate::discovery;
    use discovery::state_machine::{Input, Output};
    use lele_bevy_state_machine::traits::StateMachine;
    use vocabulary;

    #[test]
    fn test_usage() {
        let state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        assert!(state.room.is_none());
    }

    #[test]
    fn test_usage_1() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        let peers = vec![
            vocabulary::Peer {
                id: vocabulary::PeerId::from("me"),
                addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
            },
            vocabulary::Peer {
                id: vocabulary::PeerId::from("a"),
                addrs: vec![vocabulary::PeerAddr::from("/ip4/2")],
            },
            vocabulary::Peer {
                id: vocabulary::PeerId::from("b"),
                addrs: Vec::new(),
            },
        ];
        state.add_candidates(peers, vocabulary::UnixTime::from_secs(1));
        assert_eq!(state.candidates.len(), 1);
        assert!(
            state
                .candidates
                .contains_key(&vocabulary::PeerId::from("a"))
        );
    }

    #[test]
    fn test_usage_2() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        state.connected.insert(vocabulary::PeerId::from("a"));
        let room = discovery::RoomName::from("r");
        let mut outputs = state.handle_command(
            discovery::Command::Create(room),
            vocabulary::UnixTime::from_secs(1),
        );
        assert!(state.room.is_some());
        outputs.extend(state.handle_command(
            discovery::Command::Leave,
            vocabulary::UnixTime::from_secs(2),
        ));
        assert!(state.room.is_none());
        assert!(matches!(
            outputs.as_slice(),
            [
                Output::NetCommand(vocabulary::NetCommand::PeerExchange { .. }),
                Output::Notify(discovery::Event::Joined(_)),
                Output::NetCommand(vocabulary::NetCommand::PeerExchange { .. }),
                Output::Notify(discovery::Event::Left(_)),
            ]
        ));
    }

    #[test]
    fn test_empty_room_rejected() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        let outputs = state.handle_command(
            discovery::Command::Create(discovery::RoomName::from("   ")),
            vocabulary::UnixTime::from_secs(1),
        );
        assert_eq!(outputs.len(), 0);
        assert!(state.room.is_none());
    }

    #[test]
    fn watching_a_lobby_room_holds_its_history() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        let room = discovery::RoomName::from("r");
        state.lobby.insert(
            room.clone(),
            discovery::Room {
                room_size: discovery::RoomSize::DEFAULT,
                created_at: vocabulary::UnixTime::from_secs(3),
                members: std::collections::BTreeMap::new(),
            },
        );
        let outputs = state.handle_command(
            discovery::Command::Watch(room.clone()),
            vocabulary::UnixTime::from_secs(4),
        );
        assert_eq!(outputs, Vec::new());
        assert!(state.held_rooms.contains_key(&room));
    }

    #[test]
    fn test_usage_3() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        let outputs = state.handle_net_event(
            vocabulary::NetEvent::PeerConnected(vocabulary::PeerId::from("a")),
            vocabulary::UnixTime::from_secs(1),
        );
        assert!(state.connected.contains(&vocabulary::PeerId::from("a")));
        assert!(matches!(
            outputs.as_slice(),
            [Output::NetCommand(vocabulary::NetCommand::PeerExchange { peer_id, .. })] if peer_id.as_str() == "a"
        ));
        let _ = state.handle_net_event(
            vocabulary::NetEvent::PeerDisconnected(vocabulary::PeerId::from("a")),
            vocabulary::UnixTime::from_secs(2),
        );
        assert!(state.connected.is_empty());
    }

    #[test]
    fn test_usage_4() {
        let state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: vec![vocabulary::PeerAddr::from("/ip4/9")],
        });
        assert_eq!(state.me.id, vocabulary::PeerId::from("me"));
        assert!(state.room.is_none());
        assert!(state.lobby.is_empty());
        assert!(!state.is_lobby_fetched);
    }

    #[test]
    fn test_usage_5() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        let room = discovery::RoomName::from("r");
        let outputs = state.update(
            Input::Command(discovery::Command::Join(room.clone())),
            vocabulary::UnixTime::from_secs(1),
        );
        assert_eq!(
            outputs,
            vec![Output::Notify(discovery::Event::Joined(room))]
        );
    }

    #[test]
    fn own_addrs_changed_replaces_own_addrs() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
        });
        let addrs = vec![vocabulary::PeerAddr::from("/ip4/2")];
        state.update(
            Input::OwnAddrsChanged(addrs.clone()),
            vocabulary::UnixTime::from_secs(1),
        );
        assert_eq!(state.me.addrs, addrs);
    }
}
