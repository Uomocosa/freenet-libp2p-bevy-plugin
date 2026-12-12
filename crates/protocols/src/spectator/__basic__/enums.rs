use crate::spectator;
use vocabulary;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpectateSlot {
    Preview,
    Stream,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpectateFreshness {
    #[default]
    Bootstrapping,
    Live,
    Repairing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapOutcome {
    RequestChunks(Vec<vocabulary::ZoneHistoryRecordKind>),
    Snapshot {
        history_prefix: vocabulary::HistoryKeyPrefix,
        snapshot: Vec<u8>,
    },
    Ignored,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InZoneOutput {
    SpectatorCountChanged(usize),
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachineOutput<Op, Snap> {
    Session {
        slot: spectator::SpectateSlot,
        output: spectator::state_machine::SpectateOutput<Op, Snap>,
    },
    SpectatorCountChanged(usize),
}
