use bevy::prelude::Message;

use crate::discovery;
use vocabulary;

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub enum Output {
    Notify(discovery::Event),
    NetCommand(vocabulary::NetCommand),
}
