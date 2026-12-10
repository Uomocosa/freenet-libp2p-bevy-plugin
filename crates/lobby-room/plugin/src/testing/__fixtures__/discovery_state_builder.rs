use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::discovery;
use crate::freenet;
use discovery::state_machine::DiscoveryState;
use vocabulary;

pub struct DiscoveryStateBuilder {
    me: vocabulary::PeerId,
    room: Option<discovery::JoinedRoom>,
    lobby: discovery::Lobby,
    connected: BTreeSet<vocabulary::PeerId>,
    freenet_peers: Vec<freenet::FreenetPeer>,
    is_lobby_fetched: bool,
    display_name: vocabulary::Username,
    held_rooms: BTreeMap<discovery::RoomName, discovery::state_machine::HeldRoomHistory>,
}

impl DiscoveryStateBuilder {
    #[must_use]
    pub fn new(me: vocabulary::PeerId) -> Self {
        Self {
            me,
            room: None,
            lobby: discovery::Lobby::default(),
            connected: BTreeSet::new(),
            freenet_peers: Vec::new(),
            is_lobby_fetched: false,
            display_name: vocabulary::Username::from(""),
            held_rooms: BTreeMap::new(),
        }
    }
}

impl DiscoveryStateBuilder {
    #[must_use]
    pub fn in_room(mut self, room: discovery::JoinedRoom) -> Self {
        self.room = Some(room);
        self
    }
    #[must_use]
    pub fn with_lobby(mut self, lobby: discovery::Lobby) -> Self {
        self.lobby = lobby;
        self
    }
    #[must_use]
    pub fn with_connected(mut self, connected: Vec<vocabulary::PeerId>) -> Self {
        self.connected = connected.into_iter().collect();
        self
    }
    #[must_use]
    pub fn with_freenet_peers(mut self, peers: Vec<freenet::FreenetPeer>) -> Self {
        self.freenet_peers = peers;
        self
    }
    #[must_use]
    pub const fn lobby_fetched(mut self) -> Self {
        self.is_lobby_fetched = true;
        self
    }
    #[must_use]
    pub fn with_display_name(mut self, display_name: vocabulary::Username) -> Self {
        self.display_name = display_name;
        self
    }
    #[must_use]
    pub fn with_held_rooms(
        mut self,
        held_rooms: BTreeMap<discovery::RoomName, discovery::state_machine::HeldRoomHistory>,
    ) -> Self {
        self.held_rooms = held_rooms;
        self
    }
    #[must_use]
    pub fn build(self) -> DiscoveryState {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: self.me,
            addrs: Vec::new(),
        });
        (
            state.room,
            state.lobby,
            state.connected,
            state.freenet_peers,
            state.is_lobby_fetched,
            state.display_name,
            state.held_rooms,
        ) = (
            self.room,
            self.lobby,
            self.connected,
            self.freenet_peers,
            self.is_lobby_fetched,
            self.display_name,
            self.held_rooms,
        );
        state
    }
}

#[cfg(test)]
mod tests {
    use super::DiscoveryStateBuilder;
    use vocabulary;

    #[test]
    fn test_usage() {
        let state = DiscoveryStateBuilder::new(vocabulary::PeerId::from("me"))
            .lobby_fetched()
            .build();
        assert!(state.is_lobby_fetched);
        assert_eq!(state.me.id, vocabulary::PeerId::from("me"));
        assert!(state.room.is_none());
    }
}
