use bevy::prelude::Message;

use vocabulary;

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub enum JoinFailure {
    ZoneGone(vocabulary::ZoneName),
    HistoryUnavailable(vocabulary::ZoneName),
}
