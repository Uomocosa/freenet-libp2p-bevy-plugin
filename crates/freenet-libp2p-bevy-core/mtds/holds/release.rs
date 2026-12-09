use std::hash::Hash;

use crate::p2p;

pub fn release<K: Eq + Hash + Clone, R: Eq>(
    holds: &mut p2p::Holds<K, R>,
    key: &K,
    role: R,
) -> p2p::Released {
    let wanted = role;
    let Some(roles) = holds.roles_mut(key) else {
        return p2p::Released::NotHeld;
    };
    let Some(index) = roles.iter().position(|held| *held == wanted) else {
        return p2p::Released::NotHeld;
    };
    roles.remove(index);
    if roles.is_empty() {
        holds.set_roles(key, None);
        return p2p::Released::Last;
    }
    p2p::Released::StillHeld {
        holds: u32::try_from(roles.len()).unwrap_or(u32::MAX),
    }
}

#[cfg(test)]
mod tests {
    use super::release;
    use crate::p2p;

    #[test]
    fn test_usage() {
        let mut holds = p2p::Holds::<String, p2p::ZoneHolder>::default();
        let key = String::from("zone-a");
        holds.hold(&key, p2p::ZoneHolder::Member);
        holds.hold(&key, p2p::ZoneHolder::Spectator);
        assert!(matches!(
            release(&mut holds, &key, p2p::ZoneHolder::Member),
            p2p::Released::StillHeld { holds: 1 }
        ));
        assert!(matches!(
            release(&mut holds, &key, p2p::ZoneHolder::Spectator),
            p2p::Released::Last
        ));
        assert!(matches!(
            release(&mut holds, &key, p2p::ZoneHolder::Member),
            p2p::Released::NotHeld
        ));
        holds.hold(&key, p2p::ZoneHolder::Member);
        assert!(matches!(
            release(&mut holds, &key, p2p::ZoneHolder::Spectator),
            p2p::Released::NotHeld
        ));
    }
}
