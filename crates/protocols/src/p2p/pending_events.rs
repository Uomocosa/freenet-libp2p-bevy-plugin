use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};
use serde::Serialize;

use vocabulary;

#[derive(Resource, Deref, DerefMut, Serialize)]
pub struct PendingEvents<Payload: vocabulary::GamePayload>(pub Vec<vocabulary::Incoming<Payload>>);

impl<Payload: vocabulary::GamePayload> Default for PendingEvents<Payload> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

#[rustfmt::skip]
impl<Payload: vocabulary::GamePayload> PendingEvents<Payload> {
    pub fn take_all(&mut self) -> Vec<vocabulary::Incoming<Payload>> {
        self.split_off(0)
    }
}

#[cfg(test)]
mod tests {
    use super::PendingEvents;

    #[test]
    fn test_usage() {
        let mut e = PendingEvents::<()>::default();
        assert!(e.is_empty());
        e.push(vocabulary::Incoming::Error("oops".to_string()));
        assert_eq!(e.take_all().len(), 1);
        assert!(e.is_empty());
    }
}
