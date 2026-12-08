use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::replica_sync::traits::ReplicatedState as _;
use freenet_libp2p_bevy_core::sealing;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Action {
    public: u32,
    private: Option<sealing::Sealed<u32>>,
}

#[derive(derive_more::Deref)]
struct TestRng(u64);

impl rand_core::RngCore for TestRng {
    fn next_u32(&mut self) -> u32 {
        let bytes = self.next_u64().to_le_bytes();
        let mut four = [0_u8; 4];
        for (index, slot) in four.iter_mut().enumerate() {
            if let Some(byte) = bytes.get(index) {
                *slot = *byte;
            }
        }
        u32::from_le_bytes(four)
    }

    fn next_u64(&mut self) -> u64 {
        let Self(state) = self;
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        *state
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        for chunk in dest.chunks_mut(8) {
            let value = self.next_u64().to_le_bytes();
            for (slot, byte) in chunk.iter_mut().zip(value.iter()) {
                *slot = *byte;
            }
        }
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl rand_core::CryptoRng for TestRng {}

const CONVERGE_ROUNDS: usize = 1600;

#[rustfmt::skip]
#[must_use = "returns the scenario result"]
pub fn three_peers_author_five_actions_each_and_converge_to_identical_log(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let mut swarms = testing::log_players::<Action>(3, mode)?;
    let peer1 = swarms.peer(1)?.id.clone();
    let sealed_to_b = sealing::Sealed::try_from_recipient_value(&peer1, &77_u32, &mut TestRng(7))
        .map_err(|e| format!("seal to b: {e:?}"))?;
    for round in 0..5_u32 {
        for peer_index in 0..3 {
            let action = Action {
                public: round.saturating_mul(10).saturating_add(u32::try_from(peer_index).unwrap_or_default()),
                private: (round == 0 && peer_index == 0).then(|| sealed_to_b.clone()),
            };
            let peer_id = swarms.peer(peer_index)?.id.clone();
            let app = swarms.app_mut(peer_index)?;
            let entry = app
                .world_mut()
                .resource_mut::<replica_sync::OpLog<Action>>()
                .author(&peer_id, action);
            app.world_mut()
                .resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<Action>>>()
                .send(entry);
        }
        swarms.update_all();
    }
    swarms.run_until("converge", CONVERGE_ROUNDS, |swarms| {
        let snapshots = (0..3)
            .map(|index| {
                swarms.app(index).ok().map(|app| {
                    app.world().resource::<replica_sync::OpLog<Action>>().snapshot()
                })
            })
            .collect::<Option<Vec<_>>>();
        let Some(snapshots) = snapshots else { return false; };
        let Some(first) = snapshots.first() else { return false; };
        snapshots.len() == 3 && first.len() == 15 && snapshots.iter().all(|log| log == first)
    })?;
    let logs: Vec<_> = (0..3)
        .map(|index| {
            swarms.app(index).map(|app| {
                app.world().resource::<replica_sync::OpLog<Action>>().snapshot()
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let head_hashes: Vec<_> = (0..3)
        .map(|index| {
            swarms.app(index).map(|app| {
                app.world().resource::<replica_sync::OpLog<Action>>().head_hash()
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if logs.first() != logs.get(1) || logs.get(1) != logs.get(2) {
        return Err("logs diverged".to_owned());
    }
    if head_hashes.first() != head_hashes.get(1) || head_hashes.get(1) != head_hashes.get(2) {
        return Err("head hashes diverged".to_owned());
    }
    let sealed = logs
        .get(1)
        .and_then(|log| log.iter().find_map(|entry| entry.action.private.clone()))
        .ok_or("sealed action missing")?;
    let keypair_b = swarms.keypair(1)?;
    let keypair_c = swarms.keypair(2)?;
    let keypair_a = swarms.keypair(0)?;
    let opened = sealed
        .open(keypair_b)
        .map_err(|e| format!("b should open: {e:?}"))?;
    if opened != 77_u32 {
        return Err(format!("b opened wrong value: {opened}"));
    }
    if sealed.open(keypair_c).is_ok() {
        return Err("c should not open".to_owned());
    }
    if sealed.open(keypair_a).is_ok() {
        return Err("a should not open".to_owned());
    }
    Ok(())
}

// no test_usage necessary
