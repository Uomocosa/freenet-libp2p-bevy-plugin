use std::collections::BTreeSet;

use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::game_session;
use freenet_libp2p_bevy_core::replica_sync;
use vocabulary;

const CONVERGE_ROUNDS: usize = 400;

#[rustfmt::skip]
#[must_use = "returns the scenario result"]
pub fn three_peers_converge_on_header_and_version_gate_rejects_mismatch(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let mut swarms = testing::log_players::<vocabulary::SessionEntry<u32>>(3, mode)?;
    let mut participants = BTreeSet::new();
    for peer_index in 0..3 {
        participants.insert(swarms.peer(peer_index)?.id.clone());
    }
    let header_entry = vocabulary::SessionEntry::Header(vocabulary::SessionHeader {
        version: vocabulary::SessionVersion(String::from("v1")),
        participants: participants.clone(),
    });
    let peer0 = swarms.peer(0)?.id.clone();
    let app0 = swarms.app_mut(0)?;
    let entry = app0
        .world_mut()
        .resource_mut::<replica_sync::OpLog<vocabulary::SessionEntry<u32>>>()
        .author(&peer0, header_entry);
    app0.world_mut()
        .resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<vocabulary::SessionEntry<u32>>>>()
        .send(entry);
    swarms.update_all();
    swarms.run_until("converge on session header", CONVERGE_ROUNDS, |swarms| {
        (0..3).all(|peer_index| {
            swarms.app(peer_index).is_ok_and(|app| {
                app.world()
                    .resource::<replica_sync::OpLog<vocabulary::SessionEntry<u32>>>()
                    .entries_in_order()
                    .count()
                    == 1
            })
        })
    })?;
    let gate_v1 = game_session::SessionGate::new(vocabulary::SessionVersion(String::from("v1")));
    let gate_v2 = game_session::SessionGate::new(vocabulary::SessionVersion(String::from("v2")));
    let log_b = swarms
        .app(1)?
        .world()
        .resource::<replica_sync::OpLog<vocabulary::SessionEntry<u32>>>();
    let log_c = swarms
        .app(2)?
        .world()
        .resource::<replica_sync::OpLog<vocabulary::SessionEntry<u32>>>();
    let ready = vocabulary::SessionStatus::Ready {
        participants: participants.clone(),
    };
    if gate_v1.check(log_b) != ready {
        return Err("peer 1 did not report Ready with expected participants".to_owned());
    }
    if gate_v1.check(log_c) != ready {
        return Err("peer 2 did not report Ready with expected participants".to_owned());
    }
    let mismatch = vocabulary::SessionStatus::VersionMismatch {
        theirs: vocabulary::SessionVersion(String::from("v1")),
        mine: vocabulary::SessionVersion(String::from("v2")),
    };
    if gate_v2.check(log_c) != mismatch {
        return Err("peer 2 did not report VersionMismatch for v2 gate".to_owned());
    }
    Ok(())
}

// no test_usage necessary
