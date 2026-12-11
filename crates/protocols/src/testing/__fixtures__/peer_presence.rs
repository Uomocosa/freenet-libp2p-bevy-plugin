use std::collections::BTreeMap;

use crate::presence;
use vocabulary;

#[must_use]
pub fn peer_presence(
    id: &str,
    display_name: Option<&str>,
    zone: vocabulary::Zone,
) -> presence::PeerPresence {
    presence::PeerPresence(BTreeMap::from([(
        vocabulary::PeerId::from(id),
        presence::Whereabouts {
            zone,
            display_name: display_name.map(vocabulary::Username::from),
        },
    )]))
}

#[cfg(test)]
mod tests {
    use vocabulary;

    use super::peer_presence;

    #[test]
    fn test_usage() {
        let observed = peer_presence("bob", Some("Bob"), vocabulary::Zone::Global);
        let bob = observed
            .get(&vocabulary::PeerId::from("bob"))
            .expect("bob is present");
        assert_eq!(bob.zone, vocabulary::Zone::Global);
        assert_eq!(
            bob.display_name
                .as_ref()
                .map(ToString::to_string)
                .as_deref(),
            Some("Bob")
        );
    }
}
