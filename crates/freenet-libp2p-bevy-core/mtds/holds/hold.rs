use std::hash::Hash;

use crate::p2p;

pub fn hold<K: Eq + Hash + Clone, R: Eq>(
    holds: &mut p2p::Holds<K, R>,
    key: &K,
    role: R,
) -> p2p::Held {
    if let Some(roles) = holds.roles_mut(key) {
        roles.push(role);
        p2p::Held::Again {
            holds: u32::try_from(roles.len()).unwrap_or(u32::MAX),
        }
    } else {
        holds.set_roles(key, Some(vec![role]));
        p2p::Held::First
    }
}

#[cfg(test)]
mod tests {
    use super::hold;
    use crate::p2p;

    #[test]
    fn test_usage() {
        let mut holds = p2p::Holds::<String, p2p::ZoneHolder>::default();
        let key = String::from("zone-a");
        assert!(matches!(
            hold(&mut holds, &key, p2p::ZoneHolder::Member),
            p2p::Held::First
        ));
        assert!(matches!(
            hold(&mut holds, &key, p2p::ZoneHolder::Spectator),
            p2p::Held::Again { holds: 2 }
        ));
    }
}
