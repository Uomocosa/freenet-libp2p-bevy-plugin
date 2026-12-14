#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InZoneOutput {
    SpectatorCountChanged(usize),
}
