use bevy::prelude::Resource;

use crate::replica_sync;
use vocabulary;

#[derive(Resource)]
pub struct CapturedOutputs<Op: Send + Sync + 'static> {
    pub commands: Vec<vocabulary::NetCommand>,
    pub inputs: Vec<replica_sync::state_machine::Input<Op>>,
}

impl<Op: Send + Sync + 'static> Default for CapturedOutputs<Op> {
    fn default() -> Self {
        Self {
            commands: Vec::new(),
            inputs: Vec::new(),
        }
    }
}
