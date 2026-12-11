use crate::replica_sync;
use vocabulary;

#[must_use]
pub fn replica_received_input<Op>(data: Vec<u8>) -> replica_sync::state_machine::Input<Op> {
    replica_sync::state_machine::Input::ReplicaReceivedFromZoneMember {
        zone: vocabulary::ZoneName::from("r"),
        data,
    }
}

#[cfg(test)]
mod tests {
    use crate::replica_sync;
    use vocabulary;

    use super::replica_received_input;

    #[test]
    fn test_usage() {
        let input = replica_received_input::<u8>(vec![7]);
        let replica_sync::state_machine::Input::ReplicaReceivedFromZoneMember { zone, data } =
            input
        else {
            panic!("expected a replica received input");
        };
        assert_eq!(zone, vocabulary::ZoneName::from("r"));
        assert_eq!(data, vec![7]);
    }
}
