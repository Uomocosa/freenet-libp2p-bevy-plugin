use std::sync::{Arc, Mutex};

use bevy::prelude::Resource;
use derive_more::Deref;

use crate::discovery;

#[derive(Resource, Debug, Clone, Default, Deref)]
pub struct FreenetOutbox(pub Arc<Mutex<Vec<discovery::Lobby>>>);
