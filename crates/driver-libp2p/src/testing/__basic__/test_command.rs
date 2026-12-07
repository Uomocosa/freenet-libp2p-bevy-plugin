use freenet_libp2p_bevy_core::identity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestCommand {
    Block(identity::PeerId),
    Unblock(identity::PeerId),
}
