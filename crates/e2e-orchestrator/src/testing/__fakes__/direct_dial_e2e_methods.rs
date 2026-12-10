use std::marker::PhantomData;

use bevy::remote::RemotePlugin;
use derive_more::Deref;

use crate::testing;
use freenet_libp2p_bevy_core::p2p;

#[derive(Deref)]
pub struct DirectDialE2EMethods<Payload = u8>(PhantomData<fn() -> Payload>);

impl<Payload> Default for DirectDialE2EMethods<Payload> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<Payload> DirectDialE2EMethods<Payload> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl<Payload: p2p::traits::Message> testing::traits::E2EMethods for DirectDialE2EMethods<Payload> {
    fn register(&self, remote: RemotePlugin) -> RemotePlugin {
        let remote =
            remote.with_method_main("e2e/dial", testing::bevy_systems::e2e_dial::<Payload>);
        remote.with_method_main(
            "direct_dial/status",
            testing::bevy_systems::direct_dial_status,
        )
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;
    use bevy::remote::{RemoteMethods, RemotePlugin};

    use crate::testing;
    use crate::testing::traits::E2EMethods;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(
            testing::DirectDialE2EMethods::<u8>::default().register(RemotePlugin::default()),
        );
        let methods = app.world().resource::<RemoteMethods>();
        assert!(methods.get("e2e/dial").is_some());
        assert!(methods.get("direct_dial/status").is_some());
    }
}
