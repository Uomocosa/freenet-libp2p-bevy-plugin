#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpectatePhase {
    #[default]
    Idle,
    FetchingSnapshot,
    Live,
}
