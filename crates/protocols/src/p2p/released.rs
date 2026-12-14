#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Released {
    Last,
    StillHeld { holds: u32 },
    NotHeld,
}
