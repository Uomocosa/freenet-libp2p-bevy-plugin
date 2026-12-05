use bevy::prelude::Resource;
use derive_more::Deref;

use crate::identity;

#[derive(Resource, Debug, Deref)]
pub struct RoomPeekGame(pub identity::GameId);

#[cfg(feature = "ui")]
#[derive(Resource, Debug, Clone)]
pub struct RoomPreviewTarget {
    pub zone: identity::ZoneName,
    pub image: bevy::prelude::Handle<bevy::prelude::Image>,
}

#[cfg(feature = "ui")]
#[derive(Resource, Debug, Clone)]
pub struct RoomStreamTarget {
    pub zone: identity::ZoneName,
    pub image: bevy::prelude::Handle<bevy::prelude::Image>,
}
