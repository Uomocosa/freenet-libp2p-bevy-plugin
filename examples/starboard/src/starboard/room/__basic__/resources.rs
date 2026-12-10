use std::collections::BTreeMap;

use bevy::prelude::{Resource, Timer};
use derive_more::{Deref, DerefMut};
use freenet_libp2p_bevy_plugin::vocabulary;

use crate::starboard;

#[derive(Resource, Debug, Default, Deref)]
pub struct RoomBrushes(pub BTreeMap<vocabulary::PeerId, starboard::identity::DailyBrush>);

#[derive(Resource, Debug, Default, Deref, DerefMut)]
pub struct RemoteCursors(pub BTreeMap<vocabulary::PeerId, starboard::room::CursorUpdate>);

#[derive(Resource, Debug, Deref)]
pub struct BrushRefreshTimer(pub Timer);
