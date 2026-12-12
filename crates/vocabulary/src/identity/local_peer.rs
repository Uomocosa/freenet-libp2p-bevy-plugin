use derive_more::{Deref, DerefMut};

use crate::Peer;

/// The peer this process runs as; empty until the network driver reports Ready.
#[derive(Deref, DerefMut, Default)]
#[cfg_attr(feature = "bevy", derive(bevy_ecs::resource::Resource))]
pub struct LocalPeer(pub Option<Peer>);
