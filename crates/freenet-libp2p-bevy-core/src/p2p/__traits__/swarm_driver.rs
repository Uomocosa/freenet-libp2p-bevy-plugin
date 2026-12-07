use bevy::prelude::App;

use crate::identity;
use crate::p2p;

pub trait SwarmDriver<Payload: p2p::traits::Message>: Send + Sync + 'static {
    fn start(self: Box<Self>, game: identity::GameId, app: &mut App);
}

// no test_usage necessary
