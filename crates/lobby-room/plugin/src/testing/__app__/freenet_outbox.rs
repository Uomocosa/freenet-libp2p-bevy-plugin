use std::sync::{Arc, Mutex};

use bevy::prelude::Resource;
use derive_more::Deref;

use crate::testing;

#[derive(Resource, Debug, Clone, Default, Deref)]
pub struct FreenetOutbox(pub Arc<Mutex<Vec<testing::FreenetLobbyDelta>>>);
