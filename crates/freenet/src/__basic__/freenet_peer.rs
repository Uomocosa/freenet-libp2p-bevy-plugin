use std::net::SocketAddr;

use bevy::prelude::Reflect;
use serde::{Deserialize, Serialize};

use crate::FreenetPeerId;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Reflect)]
pub struct FreenetPeer {
    pub id: FreenetPeerId,
    pub addr: SocketAddr,
}
