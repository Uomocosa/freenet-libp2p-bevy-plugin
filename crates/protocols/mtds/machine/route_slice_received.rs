use crate::spectator;
use vocabulary;

pub fn route_slice_received<Op: Clone>(
    machine: &mut spectator::Machine<Op>,
    zone: &vocabulary::ZoneName,
    index: vocabulary::ReplicaSliceIndex,
    snapshot: Vec<u8>,
    now: vocabulary::UnixTime,
) -> Vec<spectator::MachineOutput<Op, Vec<u8>>> {
    machine.update_sessions_on_zone(
        zone,
        spectator::state_machine::SpectateInput::SliceReceived {
            zone: zone.clone(),
            index,
            snapshot,
        },
        now,
    )
}

#[cfg(test)]
mod tests {
    use super::route_slice_received;
    use crate::spectator;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut machine = spectator::Machine::<u8>::new(vocabulary::GameId::from("game"));
        assert_eq!(
            route_slice_received(
                &mut machine,
                &vocabulary::ZoneName::from("zone"),
                vocabulary::ReplicaSliceIndex(0),
                Vec::new(),
                vocabulary::UnixTime::EPOCH,
            ),
            Vec::new()
        );
    }
}
