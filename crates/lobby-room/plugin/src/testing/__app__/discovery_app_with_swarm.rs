use bevy::prelude::*;
use lele_bevy_state_machine::Now;

use crate::discovery;
use crate::p2p;
use vocabulary;

pub fn discovery_app_with_swarm() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.insert_resource(vocabulary::EngineMailbox::<u8>(Box::new(
        leyline_protocols::testing::CaptureMailbox::default(),
    )));
    let frozen = vocabulary::UnixTime::from_secs(2_000_000_000);
    app.insert_resource(Now(frozen));
    app.add_systems(
        Last,
        p2p::bevy_systems::send_net_commands::<u8>.in_set(p2p::MailboxIo::Send),
    );
    let plugin = discovery::Plugin::new(discovery::Config::default());
    Plugin::build(&plugin, &mut app);
    app
}

#[cfg(test)]
mod tests {

    use super::discovery_app_with_swarm;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut app = discovery_app_with_swarm();
        app.update();
        assert!(
            app.world()
                .get_resource::<vocabulary::EngineMailbox<u8>>()
                .is_some()
        );
    }
}
