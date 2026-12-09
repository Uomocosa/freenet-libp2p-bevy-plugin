use crate::identity;
use crate::p2p;

pub type HeldZones = p2p::Holds<identity::ZoneName, p2p::ZoneHolder>;
pub type HeldTopics = p2p::Holds<identity::Topic>;
