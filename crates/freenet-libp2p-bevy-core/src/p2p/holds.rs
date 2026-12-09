use std::collections::HashMap;
use std::hash::Hash;

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::p2p;

#[derive(Debug, Deref)]
pub struct Holds<K: Eq + Hash, R: Eq = ()>(HashMap<K, Vec<R>>);

impl<K: Eq + Hash, R: Eq> Default for Holds<K, R> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

#[atomic_delegates]
impl<K: Eq + Hash + Clone, R: Eq> Holds<K, R> {
    pub fn hold(&mut self, key: &K, role: R) -> p2p::Held {}
    pub fn release(&mut self, key: &K, role: R) -> p2p::Released {}
}

impl<K: Eq + Hash + Clone, R: Eq> Holds<K, R> {
    pub(crate) fn roles_mut(&mut self, key: &K) -> Option<&mut Vec<R>> {
        let Self(roles_by_key) = self;
        roles_by_key.get_mut(key)
    }
    pub(crate) fn set_roles(&mut self, key: &K, roles: Option<Vec<R>>) {
        let Self(roles_by_key) = self;
        if let Some(roles) = roles {
            roles_by_key.insert(key.clone(), roles);
        } else {
            roles_by_key.remove(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Holds;
    use crate::p2p;

    #[test]
    fn test_usage() {
        let mut holds = Holds::<String, p2p::ZoneHolder>::default();
        let key = String::from("zone-a");
        assert!(matches!(
            holds.hold(&key, p2p::ZoneHolder::Member),
            p2p::Held::First
        ));
        assert!(matches!(
            holds.hold(&key, p2p::ZoneHolder::Spectator),
            p2p::Held::Again { holds: 2 }
        ));
        assert!(matches!(
            holds.release(&key, p2p::ZoneHolder::Spectator),
            p2p::Released::StillHeld { holds: 1 }
        ));
        assert!(matches!(
            holds.release(&key, p2p::ZoneHolder::Member),
            p2p::Released::Last
        ));
        assert!(matches!(
            holds.release(&key, p2p::ZoneHolder::Member),
            p2p::Released::NotHeld
        ));
        assert!(matches!(
            holds.hold(&key, p2p::ZoneHolder::Member),
            p2p::Held::First
        ));
        assert!(matches!(
            holds.release(&key, p2p::ZoneHolder::Spectator),
            p2p::Released::NotHeld
        ));
        assert_eq!(holds.len(), 1);
    }
}
