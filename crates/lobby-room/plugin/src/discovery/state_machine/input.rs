use bevy::prelude::Message;

use crate::discovery;
use vocabulary;

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Command(discovery::Command),
    NetEvent(vocabulary::NetEvent),
    LobbyUpdated(discovery::Lobby),
    FreenetPeers(Vec<leyline_freenet::FreenetPeer>),
    OwnAddrsChanged(Vec<vocabulary::PeerAddr>),
}

impl From<&discovery::Command> for Input {
    fn from(command: &discovery::Command) -> Self {
        Self::Command(command.clone())
    }
}
