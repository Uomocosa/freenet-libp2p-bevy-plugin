use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};

use crate::identity;
use crate::p2p;

#[derive(Resource, Deref, DerefMut, Default)]
pub struct LocalPeer(pub Option<identity::Peer>);

#[derive(Resource, Deref, DerefMut, Default)]
pub struct ObservedAddr(pub Option<identity::PeerAddr>);

#[derive(Resource, Deref, DerefMut)]
pub struct Link<Payload: p2p::traits::Message>(pub Box<dyn p2p::traits::Link<Payload>>);

#[derive(Resource, Deref)]
pub struct DriverOverride<Payload: p2p::traits::Message>(
    pub Box<dyn p2p::traits::SwarmDriver<Payload>>,
);
