use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::game_session;
use crate::replica_sync;

#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct SessionGate(pub game_session::SessionVersion);

impl SessionGate {
    #[must_use]
    pub const fn new(my_version: game_session::SessionVersion) -> Self {
        Self(my_version)
    }
}

#[atomic_delegates]
impl SessionGate {
    #[must_use]
    pub fn check<A>(
        &self,
        log: &replica_sync::OpLog<game_session::SessionEntry<A>>,
    ) -> game_session::SessionStatus
    where
        A: Clone + Send + Sync + 'static,
    {
    }
}

#[cfg(test)]
mod tests {
    use crate::game_session;
    use crate::replica_sync;

    #[test]
    fn test_usage() {
        let gate = game_session::SessionGate::new(game_session::SessionVersion(String::from("v1")));
        let log = replica_sync::OpLog::<game_session::SessionEntry<u32>>::default();
        let status = gate.check(&log);
        assert_eq!(status, game_session::SessionStatus::NoHeaderYet);
    }
}
