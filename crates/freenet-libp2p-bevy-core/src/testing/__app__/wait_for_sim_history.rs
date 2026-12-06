use crate::identity;
use crate::p2p;
use crate::testing;

#[must_use]
pub fn wait_for_sim_history<Payload: p2p::traits::Message>(
    net: &mut testing::sim::Net<Payload>,
    player: &identity::Peer,
    prefix: &p2p::HistoryKeyPrefix,
    max_steps: u64,
) -> bool {
    let Some(player_app) = net.app(&player.id) else {
        return false;
    };
    let mut events = testing::libp2p_event_cursor(player_app);
    net.run_until(max_steps, |net| {
        let Some(player_app) = net.app(&player.id) else {
            return false;
        };
        let messages = player_app
            .world()
            .resource::<bevy::prelude::Messages<p2p::Libp2pEvent>>();
        events.read(messages).any(|event| {
            matches!(
                event,
                p2p::Libp2pEvent::HistoryRecordStored {
                    id: p2p::ZoneHistoryRecordKind::Manifest(stored),
                } if stored == prefix
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use crate::testing;

    use super::wait_for_sim_history;

    #[test]
    fn test_usage() {
        let prepared = testing::sim_spectator_pair();
        assert!(prepared.is_some(), "the two peers never prepared");
        let Some((mut net, player, _spectator, _zone, prefix)) = prepared else {
            return;
        };
        assert!(wait_for_sim_history(&mut net, &player, &prefix, 200));
    }
}
