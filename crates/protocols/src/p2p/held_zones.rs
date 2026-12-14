use crate::p2p;
use vocabulary;

pub type HeldZones = p2p::Holds<vocabulary::ZoneName, p2p::ZoneHolder>;

// no test_usage necessary
