use crate::spectator;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachineOutput<Op, Snap> {
    Session {
        slot: spectator::SpectateSlot,
        output: spectator::state_machine::SpectateOutput<Op, Snap>,
    },
    SpectatorCountChanged(usize),
}
