use bevy::prelude::Message;

use crate::spectator;
use vocabulary;

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub enum SpectateCommand {
    Start {
        slot: spectator::SpectateSlot,
        zone: vocabulary::ZoneName,
        history_prefix: vocabulary::HistoryKeyPrefix,
    },
    Stop {
        slot: spectator::SpectateSlot,
    },
}
