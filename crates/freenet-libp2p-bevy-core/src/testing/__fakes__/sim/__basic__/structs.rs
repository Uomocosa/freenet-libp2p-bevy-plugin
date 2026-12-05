#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Link {
    pub latency_steps: u32,
    pub is_partitioned: bool,
}
