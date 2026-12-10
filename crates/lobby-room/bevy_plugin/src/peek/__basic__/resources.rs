use bevy::prelude::Resource;
use derive_more::Deref;

use vocabulary;

#[derive(Resource, Debug, Deref)]
pub struct RoomPeekGame(pub vocabulary::GameId);

#[cfg(feature = "ui")]
#[derive(Resource, Debug, Clone)]
pub struct RoomPreviewTarget {
    pub zone: vocabulary::ZoneName,
    pub image: bevy::prelude::Handle<bevy::prelude::Image>,
}

#[cfg(feature = "ui")]
#[derive(Resource, Debug, Clone)]
pub struct RoomStreamTarget {
    pub zone: vocabulary::ZoneName,
    pub image: bevy::prelude::Handle<bevy::prelude::Image>,
}
