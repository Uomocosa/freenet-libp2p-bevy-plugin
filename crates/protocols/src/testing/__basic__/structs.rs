use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::p2p;

pub struct Node<Payload: p2p::traits::Message> {
    pub commands: UnboundedSender<p2p::Command<Payload>>,
    pub events: UnboundedReceiver<p2p::Event<Payload>>,
    pub handle: tokio::task::JoinHandle<()>,
}
