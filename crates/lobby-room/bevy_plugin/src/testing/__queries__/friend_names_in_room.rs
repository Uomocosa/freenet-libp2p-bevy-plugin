use std::collections::BTreeMap;

use crate::discovery;
use vocabulary;

#[must_use]
pub fn friend_names_in_room<'a>(
    names: &'a BTreeMap<discovery::RoomName, Vec<vocabulary::Username>>,
    room: &str,
) -> &'a [vocabulary::Username] {
    names
        .get(&discovery::RoomName::from(room))
        .map(Vec::as_slice)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crate::discovery;
    use vocabulary;

    use super::friend_names_in_room;

    #[test]
    fn test_usage() {
        let names = BTreeMap::from([(
            discovery::RoomName::from("alpha"),
            vec![vocabulary::Username::from("Alice")],
        )]);
        assert_eq!(
            friend_names_in_room(&names, "alpha"),
            &[vocabulary::Username::from("Alice")]
        );
        assert_eq!(friend_names_in_room(&names, "missing"), []);
    }
}
