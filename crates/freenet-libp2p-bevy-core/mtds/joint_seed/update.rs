use crate::commit_reveal;

pub fn update(
    state: &mut commit_reveal::JointSeed,
    message: commit_reveal::CommitRevealMessage,
) -> Vec<commit_reveal::JointSeedOutput> {
    match message {
        commit_reveal::CommitRevealMessage::Commit { from, commitment } => {
            if !state.participants.contains(&from) {
                return vec![commit_reveal::JointSeedOutput::Rejected {
                    from,
                    reason: commit_reveal::JointSeedRejectionReason::NonParticipant,
                }];
            }
            if state.phase != commit_reveal::JointSeedPhase::CollectingCommits
                || state.commitments.contains_key(&from)
            {
                return vec![commit_reveal::JointSeedOutput::Rejected {
                    from,
                    reason: commit_reveal::JointSeedRejectionReason::DuplicateCommit,
                }];
            }
            state.commitments.insert(from, commitment);
            if state.commitments.len() == state.participants.len() {
                state.phase = commit_reveal::JointSeedPhase::CollectingReveals;
            }
            Vec::new()
        }
        commit_reveal::CommitRevealMessage::Reveal { from, share, nonce } => {
            if !state.participants.contains(&from) {
                return vec![commit_reveal::JointSeedOutput::Rejected {
                    from,
                    reason: commit_reveal::JointSeedRejectionReason::NonParticipant,
                }];
            }
            if state.phase == commit_reveal::JointSeedPhase::CollectingCommits {
                return vec![commit_reveal::JointSeedOutput::Rejected {
                    from,
                    reason: commit_reveal::JointSeedRejectionReason::RevealBeforeAllCommits,
                }];
            }
            if state.phase != commit_reveal::JointSeedPhase::CollectingReveals {
                return Vec::new();
            }
            if state.shares.contains_key(&from) {
                return vec![commit_reveal::JointSeedOutput::Rejected {
                    from,
                    reason: commit_reveal::JointSeedRejectionReason::DuplicateReveal,
                }];
            }
            let Some(expected_commitment) = state.commitments.get(&from).copied() else {
                return vec![commit_reveal::JointSeedOutput::Rejected {
                    from,
                    reason: commit_reveal::JointSeedRejectionReason::RevealBeforeAllCommits,
                }];
            };
            let actual_commitment = commit_reveal::ShareCommitment::from_share(&share, &nonce);
            if actual_commitment != expected_commitment {
                state.phase = commit_reveal::JointSeedPhase::Failed;
                return vec![commit_reveal::JointSeedOutput::Rejected {
                    from,
                    reason: commit_reveal::JointSeedRejectionReason::CommitmentMismatch,
                }];
            }
            state.shares.insert(from, share);
            if state.shares.len() != state.participants.len() {
                return Vec::new();
            }
            let mut seed = [0_u8; 32];
            for participant in &state.participants {
                if let Some(participant_share) = state.shares.get(participant) {
                    for (slot, byte) in seed.iter_mut().zip(participant_share.iter()) {
                        *slot ^= *byte;
                    }
                }
            }
            state.phase = commit_reveal::JointSeedPhase::Done;
            vec![commit_reveal::JointSeedOutput::SeedReady(seed)]
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::update;
    use crate::commit_reveal;
    use crate::identity;

    #[test]
    fn test_usage() {
        let a = identity::PeerId::from("a");
        let b = identity::PeerId::from("b");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        participants.insert(b.clone());
        let mut state = commit_reveal::JointSeed::new(participants);
        let share_a = commit_reveal::SeedShare([1_u8; 32]);
        let nonce_a = commit_reveal::RevealNonce([9_u8; 32]);
        let share_b = commit_reveal::SeedShare([2_u8; 32]);
        let nonce_b = commit_reveal::RevealNonce([8_u8; 32]);
        let commitment_a = commit_reveal::ShareCommitment::from_share(&share_a, &nonce_a);
        let commitment_b = commit_reveal::ShareCommitment::from_share(&share_b, &nonce_b);
        assert_eq!(
            update(
                &mut state,
                commit_reveal::CommitRevealMessage::Commit {
                    from: a.clone(),
                    commitment: commitment_a
                }
            ),
            Vec::new()
        );
        assert_eq!(
            update(
                &mut state,
                commit_reveal::CommitRevealMessage::Commit {
                    from: b.clone(),
                    commitment: commitment_b
                }
            ),
            Vec::new()
        );
        assert_eq!(
            update(
                &mut state,
                commit_reveal::CommitRevealMessage::Reveal {
                    from: a,
                    share: share_a,
                    nonce: nonce_a
                }
            ),
            Vec::new()
        );
        let outputs = update(
            &mut state,
            commit_reveal::CommitRevealMessage::Reveal {
                from: b,
                share: share_b,
                nonce: nonce_b,
            },
        );
        let mut expected = [0_u8; 32];
        for (slot, (left, right)) in expected.iter_mut().zip(share_a.iter().zip(share_b.iter())) {
            *slot = *left ^ *right;
        }
        assert_eq!(
            outputs,
            vec![commit_reveal::JointSeedOutput::SeedReady(expected)]
        );
    }

    #[test]
    fn three_participants_happy_path() {
        let a = identity::PeerId::from("a");
        let b = identity::PeerId::from("b");
        let c = identity::PeerId::from("c");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        participants.insert(b.clone());
        participants.insert(c.clone());
        let mut state = commit_reveal::JointSeed::new(participants);
        let share_a = commit_reveal::SeedShare([1_u8; 32]);
        let nonce_a = commit_reveal::RevealNonce([11_u8; 32]);
        let share_b = commit_reveal::SeedShare([2_u8; 32]);
        let nonce_b = commit_reveal::RevealNonce([22_u8; 32]);
        let share_c = commit_reveal::SeedShare([3_u8; 32]);
        let nonce_c = commit_reveal::RevealNonce([33_u8; 32]);
        assert_eq!(
            update(
                &mut state,
                commit_reveal::CommitRevealMessage::Commit {
                    from: a.clone(),
                    commitment: commit_reveal::ShareCommitment::from_share(&share_a, &nonce_a)
                }
            ),
            Vec::new()
        );
        assert_eq!(
            update(
                &mut state,
                commit_reveal::CommitRevealMessage::Commit {
                    from: b.clone(),
                    commitment: commit_reveal::ShareCommitment::from_share(&share_b, &nonce_b)
                }
            ),
            Vec::new()
        );
        assert_eq!(
            update(
                &mut state,
                commit_reveal::CommitRevealMessage::Commit {
                    from: c.clone(),
                    commitment: commit_reveal::ShareCommitment::from_share(&share_c, &nonce_c)
                }
            ),
            Vec::new()
        );
        assert_eq!(
            update(
                &mut state,
                commit_reveal::CommitRevealMessage::Reveal {
                    from: a,
                    share: share_a,
                    nonce: nonce_a
                }
            ),
            Vec::new()
        );
        assert_eq!(
            update(
                &mut state,
                commit_reveal::CommitRevealMessage::Reveal {
                    from: b,
                    share: share_b,
                    nonce: nonce_b
                }
            ),
            Vec::new()
        );
        let outputs = update(
            &mut state,
            commit_reveal::CommitRevealMessage::Reveal {
                from: c,
                share: share_c,
                nonce: nonce_c,
            },
        );
        let mut expected = [0_u8; 32];
        for index in 0..32 {
            expected[index] = share_a[index] ^ share_b[index] ^ share_c[index];
        }
        assert_eq!(
            outputs,
            vec![commit_reveal::JointSeedOutput::SeedReady(expected)]
        );
    }

    #[test]
    fn reveal_before_all_commits_is_rejected() {
        let a = identity::PeerId::from("a");
        let b = identity::PeerId::from("b");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        participants.insert(b);
        let mut state = commit_reveal::JointSeed::new(participants);
        let share_a = commit_reveal::SeedShare([1_u8; 32]);
        let nonce_a = commit_reveal::RevealNonce([9_u8; 32]);
        assert_eq!(
            update(
                &mut state,
                commit_reveal::CommitRevealMessage::Commit {
                    from: a.clone(),
                    commitment: commit_reveal::ShareCommitment::from_share(&share_a, &nonce_a)
                }
            ),
            Vec::new()
        );
        let outputs = update(
            &mut state,
            commit_reveal::CommitRevealMessage::Reveal {
                from: a.clone(),
                share: share_a,
                nonce: nonce_a,
            },
        );
        assert_eq!(
            outputs,
            vec![commit_reveal::JointSeedOutput::Rejected {
                from: a,
                reason: commit_reveal::JointSeedRejectionReason::RevealBeforeAllCommits
            }]
        );
    }

    #[test]
    fn wrong_nonce_is_rejected() {
        let a = identity::PeerId::from("a");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        let mut state = commit_reveal::JointSeed::new(participants);
        let share_a = commit_reveal::SeedShare([1_u8; 32]);
        let nonce_a = commit_reveal::RevealNonce([9_u8; 32]);
        assert_eq!(
            update(
                &mut state,
                commit_reveal::CommitRevealMessage::Commit {
                    from: a.clone(),
                    commitment: commit_reveal::ShareCommitment::from_share(&share_a, &nonce_a)
                }
            ),
            Vec::new()
        );
        let outputs = update(
            &mut state,
            commit_reveal::CommitRevealMessage::Reveal {
                from: a.clone(),
                share: share_a,
                nonce: commit_reveal::RevealNonce([0_u8; 32]),
            },
        );
        assert_eq!(
            outputs,
            vec![commit_reveal::JointSeedOutput::Rejected {
                from: a,
                reason: commit_reveal::JointSeedRejectionReason::CommitmentMismatch
            }]
        );
    }

    #[test]
    fn non_participant_is_rejected() {
        let a = identity::PeerId::from("a");
        let outsider = identity::PeerId::from("outsider");
        let mut participants = BTreeSet::new();
        participants.insert(a);
        let mut state = commit_reveal::JointSeed::new(participants);
        let share = commit_reveal::SeedShare([1_u8; 32]);
        let nonce = commit_reveal::RevealNonce([9_u8; 32]);
        let outputs = update(
            &mut state,
            commit_reveal::CommitRevealMessage::Commit {
                from: outsider.clone(),
                commitment: commit_reveal::ShareCommitment::from_share(&share, &nonce),
            },
        );
        assert_eq!(
            outputs,
            vec![commit_reveal::JointSeedOutput::Rejected {
                from: outsider,
                reason: commit_reveal::JointSeedRejectionReason::NonParticipant
            }]
        );
    }

    #[test]
    fn duplicate_commit_is_rejected() {
        let a = identity::PeerId::from("a");
        let b = identity::PeerId::from("b");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        participants.insert(b);
        let mut state = commit_reveal::JointSeed::new(participants);
        let share_a = commit_reveal::SeedShare([1_u8; 32]);
        let nonce_a = commit_reveal::RevealNonce([9_u8; 32]);
        let commitment = commit_reveal::ShareCommitment::from_share(&share_a, &nonce_a);
        assert_eq!(
            update(
                &mut state,
                commit_reveal::CommitRevealMessage::Commit {
                    from: a.clone(),
                    commitment
                }
            ),
            Vec::new()
        );
        let outputs = update(
            &mut state,
            commit_reveal::CommitRevealMessage::Commit {
                from: a.clone(),
                commitment,
            },
        );
        assert_eq!(
            outputs,
            vec![commit_reveal::JointSeedOutput::Rejected {
                from: a,
                reason: commit_reveal::JointSeedRejectionReason::DuplicateCommit
            }]
        );
    }

    #[test]
    fn same_messages_in_same_order_produce_same_seed() {
        let a = identity::PeerId::from("a");
        let b = identity::PeerId::from("b");
        let c = identity::PeerId::from("c");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        participants.insert(b.clone());
        participants.insert(c);
        let share_a = commit_reveal::SeedShare([10_u8; 32]);
        let nonce_a = commit_reveal::RevealNonce([1_u8; 32]);
        let share_b = commit_reveal::SeedShare([20_u8; 32]);
        let nonce_b = commit_reveal::RevealNonce([2_u8; 32]);
        let share_c = commit_reveal::SeedShare([30_u8; 32]);
        let nonce_c = commit_reveal::RevealNonce([3_u8; 32]);
        let messages = vec![
            commit_reveal::CommitRevealMessage::Commit {
                from: a.clone(),
                commitment: commit_reveal::ShareCommitment::from_share(&share_a, &nonce_a),
            },
            commit_reveal::CommitRevealMessage::Commit {
                from: b.clone(),
                commitment: commit_reveal::ShareCommitment::from_share(&share_b, &nonce_b),
            },
            commit_reveal::CommitRevealMessage::Commit {
                from: identity::PeerId::from("c"),
                commitment: commit_reveal::ShareCommitment::from_share(&share_c, &nonce_c),
            },
            commit_reveal::CommitRevealMessage::Reveal {
                from: a,
                share: share_a,
                nonce: nonce_a,
            },
            commit_reveal::CommitRevealMessage::Reveal {
                from: b,
                share: share_b,
                nonce: nonce_b,
            },
            commit_reveal::CommitRevealMessage::Reveal {
                from: identity::PeerId::from("c"),
                share: share_c,
                nonce: nonce_c,
            },
        ];
        let mut left = commit_reveal::JointSeed::new(participants.clone());
        let mut right = commit_reveal::JointSeed::new(participants);
        let mut left_out = Vec::new();
        let mut right_out = Vec::new();
        for message in &messages {
            left_out.extend(update(&mut left, message.clone()));
            right_out.extend(update(&mut right, message.clone()));
        }
        assert_eq!(left_out, right_out);
        assert!(matches!(
            left_out.as_slice(),
            [commit_reveal::JointSeedOutput::SeedReady(_)]
        ));
    }

    #[cfg(feature = "testing")]
    #[rustfmt::skip]
    #[test]
    fn eight_peers_converge_to_same_joint_seed_via_oplog() {
        use crate::replica_sync; use crate::replica_sync::traits::ReplicatedState; use crate::testing;
        let Some(testing::SimLogPlayers { mut net, peers, keypairs: _k, zone: _z }) = testing::sim_log_players::<commit_reveal::CommitRevealMessage>(8) else { panic!("sim_log_players setup failed"); };
        let participants = peers.iter().map(|p| p.id.clone()).collect::<BTreeSet<_>>();
        let mut shares = Vec::new(); let mut nonces = Vec::new(); let mut committed = vec![false; peers.len()]; let mut revealed = vec![false; peers.len()];
        for index in 0..peers.len() {
            let (mut sb, mut nb) = ([0_u8; 32], [0_u8; 32]);
            sb[0] = u8::try_from(index).unwrap_or_default(); nb[0] = u8::try_from(index).unwrap_or_default();
            shares.push(commit_reveal::SeedShare(sb)); nonces.push(commit_reveal::RevealNonce(nb));
        }
        assert!(net.run_until(800, |net| {
            for (i, peer) in peers.iter().enumerate() {
                if !committed[i] {
                    let msg = commit_reveal::CommitRevealMessage::Commit { from: peer.id.clone(), commitment: commit_reveal::ShareCommitment::from_share(&shares[i], &nonces[i]) };
                    let e = net.app_mut(&peer.id).expect("app").world_mut().resource_mut::<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>().author(&peer.id, msg);
                    net.app_mut(&peer.id).expect("app").world_mut().resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>>().send(e);
                    committed[i] = true;
                }
                let n = net.app(&peer.id).expect("app").world().resource::<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>().entries_in_order().filter(|(_, m)| matches!(m, commit_reveal::CommitRevealMessage::Commit { .. })).count();
                if n == peers.len() && !revealed[i] {
                    let msg = commit_reveal::CommitRevealMessage::Reveal { from: peer.id.clone(), share: shares[i], nonce: nonces[i] };
                    let e = net.app_mut(&peer.id).expect("app").world_mut().resource_mut::<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>().author(&peer.id, msg);
                    net.app_mut(&peer.id).expect("app").world_mut().resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>>().send(e);
                    revealed[i] = true;
                }
            }
            let mut logs = peers.iter().map(|p| net.app(&p.id).expect("app").world().resource::<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>().snapshot());
            let Some(first) = logs.next() else { return false; };
            logs.all(|l| l == first) && first.len() == peers.len() * 2
        }));
        let mut first_seed = None;
        for peer in &peers {
            let mut state = commit_reveal::JointSeed::new(participants.clone()); let mut out = Vec::new();
            for (_, message) in net.app(&peer.id).expect("app").world().resource::<replica_sync::OpLog<commit_reveal::CommitRevealMessage>>().entries_in_order() { out.extend(update(&mut state, message.clone())); }
            let seed = out.into_iter().find_map(|o| match o { commit_reveal::JointSeedOutput::SeedReady(s) => Some(s), commit_reveal::JointSeedOutput::Rejected { .. } => None }).expect("seed");
            match &first_seed { Some(expected) => assert_eq!(&seed, expected), None => first_seed = Some(seed) }
        }
    }
}
