use bevy::prelude::App;

use vocabulary;

#[must_use]
pub fn ready_peer(app: &App) -> Option<vocabulary::Peer> {
    app.world()
        .get_resource::<vocabulary::LocalPeer>()
        .and_then(|local| local.as_ref().cloned())
}

#[cfg(test)]
mod tests {
    use crate::testing;

    use super::ready_peer;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new();
        app.insert_resource(vocabulary::LocalPeer::default());
        assert!(ready_peer(&app).is_none());
        let peer = testing::peer("a", &[]);
        *app.world_mut().resource_mut::<vocabulary::LocalPeer>() =
            vocabulary::LocalPeer(Some(peer.clone()));
        assert_eq!(ready_peer(&app), Some(peer));
    }
}
