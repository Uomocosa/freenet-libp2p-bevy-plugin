#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    #[default]
    Idle,
    FetchingSnapshotFromZoneMember,
    FetchingHistoryFromKademlia,
    Ready,
    Failed,
}
