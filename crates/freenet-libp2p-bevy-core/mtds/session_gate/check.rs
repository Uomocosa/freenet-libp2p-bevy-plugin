use crate::game_session;
use crate::replica_sync;

#[must_use]
pub fn check<A>(
    gate: &game_session::SessionGate,
    log: &replica_sync::OpLog<game_session::SessionEntry<A>>,
) -> game_session::SessionStatus
where
    A: Clone + Send + Sync + 'static,
{
    let mut entries = log.entries_in_order();
    let Some((_, first_entry)) = entries.next() else {
        return game_session::SessionStatus::NoHeaderYet;
    };
    match first_entry {
        game_session::SessionEntry::Action(_) => game_session::SessionStatus::ActionBeforeHeader,
        game_session::SessionEntry::Header(header) => {
            for (_, entry) in entries {
                if matches!(entry, game_session::SessionEntry::Header(_)) {
                    return game_session::SessionStatus::MultipleHeaders;
                }
            }
            let my_version: &game_session::SessionVersion = gate;
            if header.version != *my_version {
                return game_session::SessionStatus::VersionMismatch {
                    theirs: header.version.clone(),
                    mine: my_version.clone(),
                };
            }
            game_session::SessionStatus::Ready {
                participants: header.participants.clone(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::check;
    use crate::game_session;
    use crate::identity;
    use crate::replica_sync;
    use crate::replica_sync::traits::ReplicatedState;
    #[cfg(feature = "testing")]
    use crate::testing;

    #[test]
    fn test_usage() {
        let gate = game_session::SessionGate::new(game_session::SessionVersion(String::from("v1")));
        let log = replica_sync::OpLog::<game_session::SessionEntry<u32>>::default();
        let status = check(&gate, &log);
        assert_eq!(status, game_session::SessionStatus::NoHeaderYet);
    }

    #[test]
    fn no_header_yet_when_log_is_empty() {
        let gate = game_session::SessionGate::new(game_session::SessionVersion(String::from("v1")));
        let log = replica_sync::OpLog::<game_session::SessionEntry<u32>>::default();
        assert_eq!(check(&gate, &log), game_session::SessionStatus::NoHeaderYet);
    }

    #[test]
    fn ready_when_first_entry_is_matching_header() {
        let a = identity::PeerId::from("a");
        let b = identity::PeerId::from("b");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        participants.insert(b);
        let mut log = replica_sync::OpLog::<game_session::SessionEntry<u32>>::default();
        let key = replica_sync::LogEntryKey {
            lamport: 1,
            author: a,
            seq: 0,
        };
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: 0,
            },
            &replica_sync::LogEntry {
                key,
                action: game_session::SessionEntry::Header(game_session::SessionHeader {
                    version: game_session::SessionVersion(String::from("v1")),
                    participants: participants.clone(),
                }),
            },
        );
        let gate = game_session::SessionGate::new(game_session::SessionVersion(String::from("v1")));
        assert_eq!(
            check(&gate, &log),
            game_session::SessionStatus::Ready { participants }
        );
    }

    #[test]
    fn version_mismatch_when_header_version_differs() {
        let a = identity::PeerId::from("a");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        let mut log = replica_sync::OpLog::<game_session::SessionEntry<u32>>::default();
        let key = replica_sync::LogEntryKey {
            lamport: 1,
            author: a,
            seq: 0,
        };
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: 0,
            },
            &replica_sync::LogEntry {
                key,
                action: game_session::SessionEntry::Header(game_session::SessionHeader {
                    version: game_session::SessionVersion(String::from("v1")),
                    participants,
                }),
            },
        );
        let gate = game_session::SessionGate::new(game_session::SessionVersion(String::from("v2")));
        assert_eq!(
            check(&gate, &log),
            game_session::SessionStatus::VersionMismatch {
                theirs: game_session::SessionVersion(String::from("v1")),
                mine: game_session::SessionVersion(String::from("v2")),
            }
        );
    }

    #[test]
    fn multiple_headers_when_second_header_exists() {
        let a = identity::PeerId::from("a");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        let mut log = replica_sync::OpLog::<game_session::SessionEntry<u32>>::default();
        let first = replica_sync::LogEntryKey {
            lamport: 1,
            author: a.clone(),
            seq: 0,
        };
        let second = replica_sync::LogEntryKey {
            lamport: 2,
            author: a,
            seq: 1,
        };
        let header = game_session::SessionEntry::Header(game_session::SessionHeader {
            version: game_session::SessionVersion(String::from("v1")),
            participants,
        });
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: 0,
            },
            &replica_sync::LogEntry {
                key: first,
                action: header.clone(),
            },
        );
        log.apply(
            replica_sync::OpMeta {
                lamport: 2,
                author: 0,
            },
            &replica_sync::LogEntry {
                key: second,
                action: header,
            },
        );
        let gate = game_session::SessionGate::new(game_session::SessionVersion(String::from("v1")));
        assert_eq!(
            check(&gate, &log),
            game_session::SessionStatus::MultipleHeaders
        );
    }

    #[test]
    fn action_before_header_when_first_entry_is_action() {
        let a = identity::PeerId::from("a");
        let mut log = replica_sync::OpLog::<game_session::SessionEntry<u32>>::default();
        let key = replica_sync::LogEntryKey {
            lamport: 1,
            author: a,
            seq: 0,
        };
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: 0,
            },
            &replica_sync::LogEntry {
                key,
                action: game_session::SessionEntry::Action(7),
            },
        );
        let gate = game_session::SessionGate::new(game_session::SessionVersion(String::from("v1")));
        assert_eq!(
            check(&gate, &log),
            game_session::SessionStatus::ActionBeforeHeader
        );
    }

    #[cfg(feature = "testing")]
    #[test]
    fn three_peers_converge_on_header_and_version_gate_rejects_mismatch() {
        let Some(testing::SimLogPlayers {
            mut net,
            peers,
            keypairs: _keypairs,
            zone: _zone,
        }) = testing::sim_log_players::<game_session::SessionEntry<u32>>(3)
        else {
            panic!("sim_log_players setup failed");
        };
        let started = std::time::Instant::now();
        let mut participants = std::collections::BTreeSet::new();
        for peer in &peers {
            participants.insert(peer.id.clone());
        }
        let header_entry = game_session::SessionEntry::Header(game_session::SessionHeader {
            version: game_session::SessionVersion(String::from("v1")),
            participants: participants.clone(),
        });
        let entry = {
            let mut log = net
                .app_mut(&peers[0].id)
                .expect("app")
                .world_mut()
                .resource_mut::<replica_sync::OpLog<game_session::SessionEntry<u32>>>();
            log.author(&peers[0].id, header_entry)
        };
        net.app_mut(&peers[0].id)
            .expect("app")
            .world_mut()
            .resource_mut::<replica_sync::PendingOps<replica_sync::OpLog<game_session::SessionEntry<u32>>>>()
            .send(entry);
        net.step();
        let converged = net.run_until(400, |net| {
            peers.iter().all(|peer| {
                net.app(&peer.id)
                    .expect("app")
                    .world()
                    .resource::<replica_sync::OpLog<game_session::SessionEntry<u32>>>()
                    .entries_in_order()
                    .count()
                    == 1
            })
        });
        let elapsed = started.elapsed();
        eprintln!("3 peers header convergence wall time: {elapsed:?}");
        assert!(converged, "3 peers did not converge on session header");
        let gate_v1 =
            game_session::SessionGate::new(game_session::SessionVersion(String::from("v1")));
        let gate_v2 =
            game_session::SessionGate::new(game_session::SessionVersion(String::from("v2")));
        let log_b = net
            .app(&peers[1].id)
            .expect("app")
            .world()
            .resource::<replica_sync::OpLog<game_session::SessionEntry<u32>>>();
        let log_c = net
            .app(&peers[2].id)
            .expect("app")
            .world()
            .resource::<replica_sync::OpLog<game_session::SessionEntry<u32>>>();
        assert_eq!(
            check(&gate_v1, log_b),
            game_session::SessionStatus::Ready {
                participants: participants.clone()
            }
        );
        assert_eq!(
            check(&gate_v1, log_c),
            game_session::SessionStatus::Ready { participants }
        );
        assert_eq!(
            check(&gate_v2, log_c),
            game_session::SessionStatus::VersionMismatch {
                theirs: game_session::SessionVersion(String::from("v1")),
                mine: game_session::SessionVersion(String::from("v2")),
            }
        );
    }
}
