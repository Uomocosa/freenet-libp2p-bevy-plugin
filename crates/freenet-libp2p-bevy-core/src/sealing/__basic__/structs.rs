use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revealed<T> {
    pub value: T,
    pub salt: [u8; 32],
}
