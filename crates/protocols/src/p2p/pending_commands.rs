use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};
use serde::Serialize;
use vocabulary;

#[derive(Resource, Deref, DerefMut, Serialize)]
pub struct PendingCommands<Payload: vocabulary::GamePayload>(
    pub Vec<vocabulary::Outgoing<Payload>>,
);

impl<Payload: vocabulary::GamePayload> Default for PendingCommands<Payload> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

#[rustfmt::skip]
impl<Payload: vocabulary::GamePayload> PendingCommands<Payload> {
    pub fn take_all(&mut self) -> Vec<vocabulary::Outgoing<Payload>> {
        self.split_off(0)
    }
}

#[cfg(test)]
mod tests {
    use super::PendingCommands;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut c = PendingCommands::<()>::default();
        assert!(c.is_empty());
        c.push(vocabulary::Outgoing::Net(vocabulary::NetCommand::Dial(
            vocabulary::Peer {
                id: vocabulary::PeerId::from("p"),
                addrs: vec![],
            },
        )));
        assert_eq!(c.take_all().len(), 1);
        assert!(c.is_empty());
    }
}
