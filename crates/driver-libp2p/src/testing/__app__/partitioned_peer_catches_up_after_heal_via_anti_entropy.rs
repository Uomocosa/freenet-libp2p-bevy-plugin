use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::replica_sync::traits::ReplicatedState as _;

const SYNC_ROUNDS: usize = 1600;

#[rustfmt::skip]
#[must_use = "returns the scenario result"]
pub fn partitioned_peer_catches_up_after_heal_via_anti_entropy(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let mut swarms = testing::log_players::<u32>(3, mode)?;
    let publish = |swarms: &mut testing::Swarms, peer_index: usize, action: u32| -> Result<(), String> {
        let peer_id = swarms.peer(peer_index)?.id.clone();
        let app = swarms.app_mut(peer_index)?;
        let entry = app.world_mut().resource_mut::<replica_sync::OpLog<u32>>().author(&peer_id, action);
        app.world_mut().resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<u32>>>().send(entry);
        Ok(())
    };
    let head_hash_of = |swarms: &testing::Swarms, peer_index: usize| -> Result<replica_sync::LogHeadHash, String> {
        Ok(swarms.app(peer_index)?.world().resource::<replica_sync::OpLog<u32>>().head_hash())
    };
    let snapshot_len = |swarms: &testing::Swarms, peer_index: usize| -> Result<usize, String> {
        Ok(swarms.app(peer_index)?.world().resource::<replica_sync::OpLog<u32>>().snapshot().len())
    };

    for round in 0..5_u32 {
        for peer_index in 0..3 {
            publish(
                &mut swarms,
                peer_index,
                round.saturating_mul(10).saturating_add(u32::try_from(peer_index).unwrap_or_default()),
            )?;
        }
        swarms.update_all();
    }
    swarms.run_until("initial converge", SYNC_ROUNDS, |swarms| {
        (0..3).all(|peer_index| snapshot_len(swarms, peer_index).is_ok_and(|len| len == 15))
    })?;

    swarms.block(0, 2)?.block(1, 2)?;
    for round in 0..3_u32 {
        for (offset, peer_index) in [0_usize, 1].iter().enumerate() {
            publish(
                &mut swarms,
                *peer_index,
                100_u32
                    .saturating_add(round.saturating_mul(10))
                    .saturating_add(u32::try_from(offset).unwrap_or_default()),
            )?;
        }
        swarms.update_all();
    }
    swarms.run_until("majority converge", SYNC_ROUNDS, |swarms| {
        let Some(a) = swarms.app(0).ok().map(|app| app.world().resource::<replica_sync::OpLog<u32>>().snapshot()) else { return false; };
        let Some(b) = swarms.app(1).ok().map(|app| app.world().resource::<replica_sync::OpLog<u32>>().snapshot()) else { return false; };
        a.len() == 21 && a == b
    })?;
    let isolated_hash = head_hash_of(&swarms, 2)?;
    let majority_hash = head_hash_of(&swarms, 0)?;
    if isolated_hash == majority_hash {
        return Err("isolated peer should not have majority head during partition".to_owned());
    }
    swarms.heal(0, 2)?.heal(1, 2)?;
    swarms.run_until("catch up after heal", SYNC_ROUNDS, |swarms| {
        let snapshots = (0..3)
            .map(|index| swarms.app(index).ok().map(|app| app.world().resource::<replica_sync::OpLog<u32>>().snapshot()))
            .collect::<Option<Vec<_>>>();
        let Some(snapshots) = snapshots else { return false; };
        let Some(first) = snapshots.first() else { return false; };
        first.len() == 21 && snapshots.iter().all(|log| log == first)
    })?;
    let healed_hash = head_hash_of(&swarms, 2)?;
    if healed_hash != majority_hash {
        return Err(format!("healed peer head {healed_hash:?} != majority head {majority_hash:?}"));
    }
    Ok(())
}

// no test_usage necessary
