use crate::identity;
use crate::replica_sync;

#[must_use]
pub fn replica_received_input<Op>(data: Vec<u8>) -> replica_sync::state_machine::Input<Op> {
    replica_sync::state_machine::Input::ReplicaReceivedFromZoneMember {
        zone: identity::ZoneName::from("r"),
        data,
    }
}

#[cfg(test)]
mod tests {
    use crate::identity;
    use crate::replica_sync;

    use super::replica_received_input;

    #[test]
    fn test_usage() {
        let input = replica_received_input::<u8>(vec![7]);
        let replica_sync::state_machine::Input::ReplicaReceivedFromZoneMember { zone, data } =
            input
        else {
            panic!("expected a replica received input");
        };
        assert_eq!(zone, identity::ZoneName::from("r"));
        assert_eq!(data, vec![7]);
    }
}
