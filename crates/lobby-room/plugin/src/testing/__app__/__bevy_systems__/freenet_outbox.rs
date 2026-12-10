use bevy::prelude::{In, Res};
use bevy::remote::{BrpError, BrpResult};
use serde_json::Value;

use crate::testing;

pub fn freenet_outbox(
    In(_params): In<Option<Value>>,
    outbox: Option<Res<testing::FreenetOutbox>>,
    seam: Option<Res<testing::FreenetSeam>>,
) -> BrpResult {
    let Some(outbox) = outbox else {
        return Err(BrpError::internal("freenet seam outbox missing"));
    };
    let Some(seam) = seam else {
        return Err(BrpError::internal("freenet seam missing"));
    };
    let key = seam.lobby_key.clone();
    let drained = outbox
        .lock()
        .map_err(|_| BrpError::internal("freenet seam outbox poisoned"))?
        .drain(..)
        .collect::<Vec<_>>();
    if drained.is_empty() {
        tracing::trace!(target: "testing", key = %key, "freenet seam: outbox empty");
    } else {
        tracing::debug!(target: "testing", key = %key, drained = drained.len(), "freenet seam: outbox drained");
    }
    serde_json::to_value(testing::FreenetOutboxResponse {
        key,
        deltas: drained,
    })
    .map_err(BrpError::internal)
}
