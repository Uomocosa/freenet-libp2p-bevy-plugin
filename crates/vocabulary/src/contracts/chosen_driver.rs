#[cfg(feature = "bevy")]
use bevy_ecs::resource::Resource;
#[cfg(feature = "bevy")]
use derive_more::Deref;

use crate::{GamePayload, NetworkDriver};

/// The driver a plugin has chosen for this app, held until the engine starts it.
#[cfg(feature = "bevy")]
#[derive(Deref, Resource)]
pub struct ChosenDriver<Payload: GamePayload>(pub Box<dyn NetworkDriver<Payload>>);
