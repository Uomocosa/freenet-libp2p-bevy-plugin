use std::path::PathBuf;

use bevy::prelude::Resource;
use derive_more::{Deref, From};

#[derive(Resource, Debug, Default, Clone, PartialEq, Eq, Deref, From)]
pub struct Config(pub Option<PathBuf>);
