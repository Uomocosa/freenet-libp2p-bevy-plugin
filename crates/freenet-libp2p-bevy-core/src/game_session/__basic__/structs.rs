use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::game_session;
use crate::identity;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionHeader {
    pub version: game_session::SessionVersion,
    pub participants: BTreeSet<identity::PeerId>,
}
