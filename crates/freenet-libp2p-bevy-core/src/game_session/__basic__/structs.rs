use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::game_session;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionHeader {
    pub version: game_session::SessionVersion,
    pub participants: BTreeSet<vocabulary::PeerId>,
}
