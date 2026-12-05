use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::game_session;
use crate::identity;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionEntry<A> {
    Header(game_session::SessionHeader),
    Action(A),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionStatus {
    NoHeaderYet,
    Ready {
        participants: BTreeSet<identity::PeerId>,
    },
    VersionMismatch {
        theirs: game_session::SessionVersion,
        mine: game_session::SessionVersion,
    },
    MultipleHeaders,
    ActionBeforeHeader,
}
