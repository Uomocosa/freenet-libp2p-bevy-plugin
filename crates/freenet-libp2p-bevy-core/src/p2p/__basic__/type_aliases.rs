use crate::p2p;
use vocabulary;

pub type HeldZones = p2p::Holds<vocabulary::ZoneName, p2p::ZoneHolder>;
pub type HeldTopics = p2p::Holds<vocabulary::Topic>;
