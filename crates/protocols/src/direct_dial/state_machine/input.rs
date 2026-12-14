use bevy::prelude::Message;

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
