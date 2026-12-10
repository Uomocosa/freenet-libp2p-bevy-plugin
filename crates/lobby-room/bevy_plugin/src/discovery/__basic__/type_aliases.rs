use std::collections::BTreeMap;

use crate::discovery;
use vocabulary;

pub type Members = BTreeMap<vocabulary::PeerId, discovery::RoomMember>;
