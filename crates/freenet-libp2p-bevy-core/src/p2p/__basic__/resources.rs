use std::sync::Mutex;

use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::identity;
use crate::p2p;
use crate::p2p::{Command, Event};

#[derive(Resource, Deref, DerefMut, Default)]
pub struct LocalPeer(pub Option<identity::Peer>);

#[derive(Resource, Deref, DerefMut, Default)]
pub struct ObservedAddr(pub Option<identity::PeerAddr>);

#[derive(Resource, Deref)]
pub struct CommandSender<Payload: p2p::traits::Message>(pub UnboundedSender<Command<Payload>>);

#[derive(Resource, Deref)]
pub struct EventReceiver<Payload: p2p::traits::Message>(
    pub Mutex<Option<UnboundedReceiver<Event<Payload>>>>,
);

#[derive(Resource, Deref)]
pub struct Libp2pCommandSender(pub UnboundedSender<p2p::Libp2pCommand>);

#[derive(Resource, Deref, DerefMut)]
pub struct Link<Payload: p2p::traits::Message>(pub Box<dyn p2p::traits::Link<Payload>>);

#[derive(Resource, Deref)]
pub struct DriverOverride<Payload: p2p::traits::Message>(
    pub Box<dyn p2p::traits::SwarmDriver<Payload>>,
);
