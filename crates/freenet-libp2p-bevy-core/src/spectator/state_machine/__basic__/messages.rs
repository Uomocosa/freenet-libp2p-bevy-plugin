use bevy::prelude::Message;

use crate::p2p;
use crate::spectator;
use vocabulary;

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub enum SpectateCommand {
    Start {
        slot: spectator::SpectateSlot,
        zone: vocabulary::ZoneName,
        history_prefix: p2p::HistoryKeyPrefix,
    },
    Stop {
        slot: spectator::SpectateSlot,
    },
}
