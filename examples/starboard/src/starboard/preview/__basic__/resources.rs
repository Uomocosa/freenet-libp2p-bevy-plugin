use std::collections::BTreeMap;

use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};
use lobby_room_plugin::spectator;
use lobby_room_plugin::vocabulary;

use crate::starboard;

#[derive(Resource, Debug, Default, Deref, DerefMut)]
pub struct SlotCursors(
    pub  BTreeMap<
        spectator::SpectateSlot,
        BTreeMap<vocabulary::PeerId, starboard::room::CursorUpdate>,
    >,
);

// no test_usage necessary
