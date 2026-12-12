use std::collections::BTreeMap;
use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Resource;

use crate::spectator;
use vocabulary;

#[derive(Resource, Default)]
pub struct HistoryBootstrap<Snap> {
    pub pending: BTreeMap<vocabulary::HistoryKeyPrefix, spectator::PendingHistory>,
    pub marker: PhantomData<Snap>,
}

#[atomic_delegates]
impl<Snap> HistoryBootstrap<Snap> {
    pub(crate) fn handle_history_record(
        &mut self,
        id: &vocabulary::ZoneHistoryRecordKind,
        value: Vec<u8>,
    ) -> spectator::BootstrapOutcome {
    }
}

// no test_usage necessary
