use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InZoneInput {
    MyZone(Option<vocabulary::ZoneName>),
    Lease {
        zone: vocabulary::ZoneName,
        spectator: vocabulary::PeerId,
        until: vocabulary::UnixTime,
    },
    Tick,
}
