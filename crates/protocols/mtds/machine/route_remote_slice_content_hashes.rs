use crate::spectator;
use vocabulary;

pub fn route_remote_slice_content_hashes<Op: Clone>(
    machine: &mut spectator::Machine<Op>,
    from: &vocabulary::PeerId,
    zone: &vocabulary::ZoneName,
    local: &vocabulary::ReplicaSliceContentHashes,
    remote: &vocabulary::ReplicaSliceContentHashes,
    now: vocabulary::UnixTime,
) -> Vec<spectator::MachineOutput<Op, Vec<u8>>> {
    machine.update_sessions_on_zone(
        zone,
        spectator::state_machine::SpectateInput::RemoteSliceContentHashes {
            from: from.clone(),
            zone: zone.clone(),
            local: local.clone(),
            remote: remote.clone(),
        },
        now,
    )
}

#[cfg(test)]
mod tests {
    use super::route_remote_slice_content_hashes;
    use crate::spectator;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut machine = spectator::Machine::<u8>::new(vocabulary::GameId::from("game"));
        assert_eq!(
            route_remote_slice_content_hashes(
                &mut machine,
                &vocabulary::PeerId::from("holder"),
                &vocabulary::ZoneName::from("zone"),
                &Vec::new(),
                &Vec::new(),
                vocabulary::UnixTime::EPOCH,
            ),
            Vec::new()
        );
    }
}
