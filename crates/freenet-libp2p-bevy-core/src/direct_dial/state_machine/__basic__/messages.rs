use bevy::prelude::Message;

use crate::direct_dial;
use vocabulary;

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub enum Input {
    FriendAdded(vocabulary::Peer),
    FriendRemoved(vocabulary::PeerId),
    PeerConnected(vocabulary::PeerId),
    PeerDisconnected(vocabulary::PeerId),
    DialFailed(vocabulary::PeerId),
    PeerListenAddrs(vocabulary::Peer),
}

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub enum Output {
    Dial(vocabulary::Peer),
    SavePeerBook(direct_dial::PeerBook),
}
