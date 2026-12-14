use crate::direct_dial;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendView {
    pub id: vocabulary::PeerId,
    pub name: String,
    pub presence: direct_dial::FriendPresence,
}
