use std::sync::Mutex;
use std::time::Duration;

use bevy::prelude::Resource;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::watch::Receiver;

use crate::discovery;
use crate::freenet;
use crate::identity;

#[derive(Resource)]
pub struct FreenetSeam {
    pub heartbeat_targets: Mutex<Receiver<Vec<discovery::state_machine::HeartbeatTarget>>>,
    pub lobbies: UnboundedSender<discovery::Lobby>,
    pub freenet_peers: UnboundedSender<Vec<freenet::FreenetPeer>>,
    pub me: identity::PeerId,
    pub lobby_key: String,
    pub room_size: discovery::RoomSize,
    pub interval_between_heartbeats: Duration,
    pub last_publish_at: Mutex<Option<std::time::Instant>>,
}
