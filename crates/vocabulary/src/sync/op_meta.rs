use serde::{Deserialize, Serialize};

use crate::Author;

/// The lamport clock value and the `Author` that order one replicated op.
///
/// The pair is the op's total order: ops are compared by `lamport` first, and
/// two ops carrying the same lamport are ordered by `author`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpMeta {
    pub lamport: u32,
    pub author: Author,
}
