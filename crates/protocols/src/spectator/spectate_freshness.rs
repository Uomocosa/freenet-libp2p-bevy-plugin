#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpectateFreshness {
    #[default]
    Bootstrapping,
    Live,
    Repairing,
}
