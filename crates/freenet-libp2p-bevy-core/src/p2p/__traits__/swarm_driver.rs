use bevy::prelude::App;

use crate::p2p;

pub trait SwarmDriver<Payload: p2p::traits::Message>: Send + Sync + 'static {
    fn start(self: Box<Self>, ends: p2p::DriverEnds<Payload>, app: &mut App);
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;

    use super::SwarmDriver;

    #[test]
    fn test_usage() {
        fn assert_driver<Driver: SwarmDriver<testing::DummyMessage>>() {}
        assert_driver::<p2p::Libp2pDriver>();
    }
}
