use bevy::prelude::App;

use crate::p2p;
use vocabulary;

pub trait SwarmDriver<Payload: p2p::traits::Message>: Send + Sync + 'static {
    fn start(self: Box<Self>, game: vocabulary::GameId, app: &mut App);
}

// no test_usage necessary
