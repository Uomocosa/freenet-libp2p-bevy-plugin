use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FriendPresence {
    Offline,
    Online,
    InZone(vocabulary::ZoneName),
}
