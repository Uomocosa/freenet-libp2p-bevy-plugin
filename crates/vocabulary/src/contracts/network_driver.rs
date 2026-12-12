#[cfg(feature = "bevy")]
use bevy_ecs::world::World;

use crate::{GameId, GamePayload};

/// The network side of the engine-driver contract.
///
/// It owns the network (a libp2p swarm in production, an in-memory network in
/// tests) and, when started, installs the `EngineMailbox` the engine will talk
/// through. The engine never names a concrete driver.
#[cfg(feature = "bevy")]
pub trait NetworkDriver<Payload: GamePayload>: Send + Sync + 'static {
    fn start(self: Box<Self>, game: GameId, world: &mut World);
}

// no test_usage necessary
