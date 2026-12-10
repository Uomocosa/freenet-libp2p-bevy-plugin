use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestCommand {
    Block(vocabulary::PeerId),
    Unblock(vocabulary::PeerId),
}
