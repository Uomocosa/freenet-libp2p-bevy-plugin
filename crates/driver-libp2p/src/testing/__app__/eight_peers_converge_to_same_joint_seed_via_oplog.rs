use std::collections::BTreeSet;

use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::commit_reveal;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::replica_sync::traits::ReplicatedState as _;

const PEER_COUNT: usize = 8;
const CONVERGE_ROUNDS: usize = 800;

#[rustfmt::skip]
#[must_use = "returns the scenario result"]
pub fn eight_peers_converge_to_same_joint_seed_via_oplog(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let mut swarms = testing::log_players::<commit_reveal::CommitRevealMessage>(PEER_COUNT, mode)?;
    let mut participants = BTreeSet::new();
    for peer_index in 0..PEER_COUNT {
        participants.insert(swarms.peer(peer_index)?.id.clone());
    }
    let mut shares = Vec::new();
    let mut nonces = Vec::new();
    for peer_index in 0..PEER_COUNT {
        let peer_byte = u8::try_from(peer_index).map_err(|_| "peer index did not fit in u8".to_owned())?;
        let mut share_bytes = [0_u8; 32];
        let mut nonce_bytes = [0_u8; 32];
        if let Some(slot) = share_bytes.first_mut() { *slot = peer_byte; }
        if let Some(slot) = nonce_bytes.first_mut() { *slot = peer_byte; }
        shares.push(commit_reveal::SeedShare(share_bytes));
        nonces.push(commit_reveal::RevealNonce(nonce_bytes));
    }
    let mut committed = [false; PEER_COUNT];
    let mut revealed = [false; PEER_COUNT];
    let mut author_error: Option<String> = None;
    swarms.run_until("converge joint seed oplog", CONVERGE_ROUNDS, |swarms| {
        for peer_index in 0..PEER_COUNT {
            let already_committed = committed.get(peer_index).copied().unwrap_or(true);
            let already_revealed = revealed.get(peer_index).copied().unwrap_or(true);
            let Some(share) = shares.get(peer_index).copied() else { author_error = Some("missing share for peer".to_owned()); return true; };
            let Some(nonce) = nonces.get(peer_index).copied() else { author_error = Some("missing nonce for peer".to_owned()); return true; };
            let peer_id = match swarms.peer(peer_index) {
                Ok(peer) => peer.id.clone(),
                Err(error) => { author_error = Some(format!("peer lookup failed: {error}")); return true; }
            };
            let send = |swarms: &mut testing::Swarms, message: commit_reveal::CommitRevealMessage| -> Result<(), String> {
                let app = swarms.app_mut(peer_index)?;
                let entry = app.world_mut().resource_mut::<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>().author(&peer_id, message);
                app.world_mut().resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>>().send(entry);
                Ok(())
            };
            if !already_committed {
                let message = commit_reveal::CommitRevealMessage::Commit { from: peer_id.clone(), commitment: commit_reveal::ShareCommitment::from_share(&share, &nonce) };
                if let Err(error) = send(swarms, message) { author_error = Some(format!("commit send failed: {error}")); return true; }
                if let Some(slot) = committed.get_mut(peer_index) { *slot = true; }
            }
            let commit_count = match swarms.app(peer_index) {
                Ok(app) => app.world().resource::<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>().entries_in_order().filter(|(_, message)| matches!(message, commit_reveal::CommitRevealMessage::Commit { .. })).count(),
                Err(error) => { author_error = Some(format!("app lookup failed: {error}")); return true; }
            };
            if commit_count == PEER_COUNT && !already_revealed {
                let message = commit_reveal::CommitRevealMessage::Reveal { from: peer_id.clone(), share, nonce };
                if let Err(error) = send(swarms, message) { author_error = Some(format!("reveal send failed: {error}")); return true; }
                if let Some(slot) = revealed.get_mut(peer_index) { *slot = true; }
            }
        }
        let mut logs = (0..PEER_COUNT).map(|peer_index| swarms.app(peer_index).ok().map(|app| app.world().resource::<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>().snapshot()));
        let Some(Some(first)) = logs.next() else { return false; };
        logs.all(|log| log.is_some_and(|log| log == first)) && first.len() == PEER_COUNT * 2
    })?;
    if let Some(error) = author_error { return Err(error); }
    let mut first_seed = None;
    for peer_index in 0..PEER_COUNT {
        let mut state = commit_reveal::JointSeed::new(participants.clone());
        let mut outputs = Vec::new();
        let entries: Vec<_> = swarms.app(peer_index)?.world().resource::<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>().entries_in_order().map(|(_, message)| message.clone()).collect();
        for message in entries { outputs.extend(state.update(message)); }
        let Some(seed) = outputs.into_iter().find_map(|output| match output { commit_reveal::JointSeedOutput::SeedReady(seed) => Some(seed), commit_reveal::JointSeedOutput::Rejected { .. } => None }) else { return Err(format!("peer {peer_index} did not produce a joint seed")); };
        match &first_seed {
            Some(expected) if &seed != expected => return Err(format!("peer {peer_index} produced a different joint seed")),
            Some(_) => {}
            None => first_seed = Some(seed),
        }
    }
    Ok(())
}

// no test_usage necessary
