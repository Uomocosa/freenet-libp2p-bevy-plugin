use bevy::prelude::{In, Res};
use bevy::remote::{BrpError, BrpResult};
use serde_json::Value;

use crate::testing;

pub fn freenet_outbox(
    In(_params): In<Option<Value>>,
    outbox: Option<Res<testing::FreenetOutbox>>,
) -> BrpResult {
    let Some(outbox) = outbox else {
        return Err(BrpError::internal("freenet seam outbox missing"));
    };
    let drained = outbox
        .lock()
        .map_err(|_| BrpError::internal("freenet seam outbox poisoned"))?
        .drain(..)
        .collect::<Vec<_>>();
    tracing::debug!(
        target: "testing",
        drained = drained.len(),
        "freenet seam: outbox drained"
    );
    serde_json::to_value(drained).map_err(BrpError::internal)
}
