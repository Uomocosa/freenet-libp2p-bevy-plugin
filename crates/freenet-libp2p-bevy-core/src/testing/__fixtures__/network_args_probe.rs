use derive_more::Deref;

use crate::testing;

#[derive(Debug, Clone, Deref)]
pub struct NetworkArgsProbe(pub testing::NetworkArgs);
