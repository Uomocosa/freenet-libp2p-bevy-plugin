use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::replica_sync;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct SessionGate(pub vocabulary::SessionVersion);

impl SessionGate {
    #[must_use]
    pub const fn new(my_version: vocabulary::SessionVersion) -> Self {
        Self(my_version)
    }
}

#[atomic_delegates]
impl SessionGate {
    #[must_use]
    pub fn check<A>(
        &self,
        log: &replica_sync::OpLog<vocabulary::SessionEntry<A>>,
    ) -> vocabulary::SessionStatus
    where
        A: Clone + Send + Sync + 'static,
    {
    }
}

#[cfg(test)]
mod tests {
    use crate::game_session;
    use crate::replica_sync;
    use vocabulary;

    #[test]
    fn test_usage() {
        let gate = game_session::SessionGate::new(vocabulary::SessionVersion(String::from("v1")));
        let log = replica_sync::OpLog::<vocabulary::SessionEntry<u32>>::default();
        let status = gate.check(&log);
        assert_eq!(status, vocabulary::SessionStatus::NoHeaderYet);
    }
}
