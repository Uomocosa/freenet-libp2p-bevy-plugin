use bevy::prelude::*;
use lele_bevy_state_machine::Now;

use crate::discovery;
use crate::p2p;
use crate::time;

pub fn discovery_app_with_swarm() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.insert_resource(p2p::Link::<u8>(Box::new(
        freenet_libp2p_bevy_core::testing::sim::Link::default(),
    )));
    let frozen = time::UnixTime::from_secs(2_000_000_000);
    app.insert_resource(Now(frozen));
    app.add_systems(
        Last,
        p2p::bevy_systems::send_libp2p_commands::<u8>.in_set(p2p::P2PSet::Send),
    );
    let plugin = discovery::Plugin::new(discovery::Config::default());
    Plugin::build(&plugin, &mut app);
    app
}

#[cfg(test)]
mod tests {
    use crate::p2p;

    use super::discovery_app_with_swarm;

    #[test]
    fn test_usage() {
        let mut app = discovery_app_with_swarm();
        app.update();
        assert!(app.world().get_resource::<p2p::Link<u8>>().is_some());
    }
}
