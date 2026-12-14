use crate::spectator;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachineInput<Op, Snap> {
    Command(spectator::state_machine::SpectateCommand),
    Session(spectator::state_machine::SpectateInput<Op, Snap>),
    MyZone(Option<vocabulary::ZoneName>),
    Lease {
        zone: vocabulary::ZoneName,
        spectator: vocabulary::PeerId,
        until: vocabulary::UnixTime,
    },
}
