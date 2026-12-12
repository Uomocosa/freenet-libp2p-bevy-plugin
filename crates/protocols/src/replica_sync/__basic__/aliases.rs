use crate::peers;
use vocabulary;

pub type ZoneDetails<'a> = (
    &'a vocabulary::ZoneName,
    Option<&'a vocabulary::HistoryKeyPrefix>,
    Option<&'a vocabulary::ZoneLiveness>,
    Option<&'a peers::ZoneMembers>,
);
