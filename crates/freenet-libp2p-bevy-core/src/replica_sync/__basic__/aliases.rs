use crate::p2p;
use crate::peers;
use crate::replica_sync;
use vocabulary;

pub type ZoneDetails<'a> = (
    &'a vocabulary::ZoneName,
    Option<&'a p2p::HistoryKeyPrefix>,
    Option<&'a replica_sync::state_machine::ZoneLiveness>,
    Option<&'a peers::ZoneMembers>,
);
