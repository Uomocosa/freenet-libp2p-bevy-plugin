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
    use vocabulary;

    #[test]
    fn test_usage() {
        let a = vocabulary::PeerId::from("a");
        let b = vocabulary::PeerId::from("b");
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
        let a = vocabulary::PeerId::from("a");
        let b = vocabulary::PeerId::from("b");
        let c = vocabulary::PeerId::from("c");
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
        let a = vocabulary::PeerId::from("a");
        let b = vocabulary::PeerId::from("b");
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
        let a = vocabulary::PeerId::from("a");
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
        let a = vocabulary::PeerId::from("a");
        let outsider = vocabulary::PeerId::from("outsider");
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
        let a = vocabulary::PeerId::from("a");
        let b = vocabulary::PeerId::from("b");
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
        let a = vocabulary::PeerId::from("a");
        let b = vocabulary::PeerId::from("b");
        let c = vocabulary::PeerId::from("c");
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
                from: vocabulary::PeerId::from("c"),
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
                from: vocabulary::PeerId::from("c"),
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
}
