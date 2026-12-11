use bevy::prelude::App;

use crate::p2p;
use vocabulary;

#[must_use]
pub fn ready_peer(app: &App) -> Option<vocabulary::Peer> {
    app.world()
        .get_resource::<p2p::LocalPeer>()
        .and_then(|local| local.as_ref().cloned())
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;

    use super::ready_peer;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new();
        app.insert_resource(p2p::LocalPeer::default());
        assert!(ready_peer(&app).is_none());
        let peer = testing::peer("a", &[]);
        *app.world_mut().resource_mut::<p2p::LocalPeer>() = p2p::LocalPeer(Some(peer.clone()));
        assert_eq!(ready_peer(&app), Some(peer));
    }
}
