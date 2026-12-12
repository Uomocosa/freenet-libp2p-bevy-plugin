use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use vocabulary;

pub struct Node<Payload: vocabulary::GamePayload> {
    pub commands: UnboundedSender<vocabulary::Outgoing<Payload>>,
    pub events: UnboundedReceiver<vocabulary::Incoming<Payload>>,
    pub handle: tokio::task::JoinHandle<()>,
}
