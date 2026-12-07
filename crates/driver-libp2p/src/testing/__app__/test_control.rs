use bevy::prelude::Resource;
use derive_more::Deref;
use tokio::sync::mpsc::UnboundedSender;

use crate::testing;
use freenet_libp2p_bevy_core::identity;

#[derive(Resource, Clone, Deref)]
pub struct TestControl(UnboundedSender<testing::TestCommand>);

impl TestControl {
    #[must_use]
    pub const fn new(sender: UnboundedSender<testing::TestCommand>) -> Self {
        Self(sender)
    }
}

#[rustfmt::skip]
impl TestControl {
    pub fn block_peer(&self, peer_id: &identity::PeerId) { let _ = self.send(testing::TestCommand::Block(peer_id.clone())); }
    pub fn unblock_peer(&self, peer_id: &identity::PeerId) { let _ = self.send(testing::TestCommand::Unblock(peer_id.clone())); }
}

#[cfg(test)]
mod tests {
    use freenet_libp2p_bevy_core::identity;

    use super::TestControl;
    use crate::testing;

    #[test]
    fn test_usage() {
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
        let control = TestControl::new(sender);
        let peer = identity::PeerId::from("peer");
        control.block_peer(&peer);
        assert_eq!(
            receiver.try_recv().ok(),
            Some(testing::TestCommand::Block(peer.clone()))
        );
        control.unblock_peer(&peer);
        assert_eq!(
            receiver.try_recv().ok(),
            Some(testing::TestCommand::Unblock(peer))
        );
    }
}
