use lele_bevy_state_machine::Now;

use crate::direct_dial;
use crate::testing;
use vocabulary;

#[must_use]
pub fn friends_app_with_book(book: &direct_dial::PeerBook) -> testing::TestApp {
    let frozen = vocabulary::UnixTime::from_secs(2_000_000_000);
    let mut app = testing::TestApp::new();
    app.insert_resource(Now(frozen));
    let mut app = app.with_plugin(direct_dial::FriendsPlugin::new(direct_dial::Config::from(
        None,
    )));
    app.insert_resource(direct_dial::state_machine::DialState::from_peer_book(
        book, frozen,
    ));
    app
}

#[cfg(test)]
mod tests {
    use crate::direct_dial;

    use super::friends_app_with_book;

    #[test]
    fn test_usage() {
        let app = friends_app_with_book(&direct_dial::PeerBook::default());
        assert!(
            app.world()
                .contains_resource::<direct_dial::state_machine::DialState>()
        );
    }
}
