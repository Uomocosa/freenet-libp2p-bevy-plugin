use bevy::prelude::World;

use crate::p2p;
use vocabulary;

pub trait SwarmDriver<Payload: p2p::traits::Message>: Send + Sync + 'static {
    fn start(self: Box<Self>, game: vocabulary::GameId, world: &mut World);
}

// no test_usage necessary
