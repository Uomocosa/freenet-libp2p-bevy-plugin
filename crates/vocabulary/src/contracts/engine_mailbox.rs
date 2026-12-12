use derive_more::{Deref, DerefMut};

use crate::{GamePayload, Mailbox};

/// The mailbox resource the engine talks through.
///
/// It boxes the `Mailbox` trait so the same engine runs over any driver, and the
/// engine crate never names the driver's concrete type. A `NetworkDriver`
/// installs it when it starts.
#[derive(Deref, DerefMut)]
#[cfg_attr(feature = "bevy", derive(bevy_ecs::resource::Resource))]
pub struct EngineMailbox<Payload: GamePayload>(pub Box<dyn Mailbox<Payload>>);
