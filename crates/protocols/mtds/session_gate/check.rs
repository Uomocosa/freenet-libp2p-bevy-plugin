use crate::game_session;
use crate::replica_sync;
use vocabulary;

#[must_use]
pub fn check<A>(
    gate: &game_session::SessionGate,
    log: &replica_sync::OpLog<vocabulary::SessionEntry<A>>,
) -> vocabulary::SessionStatus
where
    A: Clone + Send + Sync + 'static,
{
    let mut entries = log.entries_in_order();
    let Some((_, first_entry)) = entries.next() else {
        return vocabulary::SessionStatus::NoHeaderYet;
    };
    match first_entry {
        vocabulary::SessionEntry::Action(_) => vocabulary::SessionStatus::ActionBeforeHeader,
        vocabulary::SessionEntry::Header(header) => {
            for (_, entry) in entries {
                if matches!(entry, vocabulary::SessionEntry::Header(_)) {
                    return vocabulary::SessionStatus::MultipleHeaders;
                }
            }
            let my_version: &vocabulary::SessionVersion = gate;
            if header.version != *my_version {
                return vocabulary::SessionStatus::VersionMismatch {
                    theirs: header.version.clone(),
                    mine: my_version.clone(),
                };
            }
            vocabulary::SessionStatus::Ready {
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
    use crate::replica_sync;
    use crate::replica_sync::traits::ReplicatedState;
    use vocabulary;
    #[test]
    fn test_usage() {
        let gate = game_session::SessionGate::new(vocabulary::SessionVersion(String::from("v1")));
        let log = replica_sync::OpLog::<vocabulary::SessionEntry<u32>>::default();
        let status = check(&gate, &log);
        assert_eq!(status, vocabulary::SessionStatus::NoHeaderYet);
    }

    #[test]
    fn no_header_yet_when_log_is_empty() {
        let gate = game_session::SessionGate::new(vocabulary::SessionVersion(String::from("v1")));
        let log = replica_sync::OpLog::<vocabulary::SessionEntry<u32>>::default();
        assert_eq!(check(&gate, &log), vocabulary::SessionStatus::NoHeaderYet);
    }

    #[test]
    fn ready_when_first_entry_is_matching_header() {
        let a = vocabulary::PeerId::from("a");
        let b = vocabulary::PeerId::from("b");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        participants.insert(b);
        let mut log = replica_sync::OpLog::<vocabulary::SessionEntry<u32>>::default();
        let key = replica_sync::LogEntryKey {
            lamport: 1,
            author: a,
            seq: 0,
        };
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: vocabulary::Author(0),
            },
            &replica_sync::LogEntry {
                key,
                action: vocabulary::SessionEntry::Header(vocabulary::SessionHeader {
                    version: vocabulary::SessionVersion(String::from("v1")),
                    participants: participants.clone(),
                }),
            },
        );
        let gate = game_session::SessionGate::new(vocabulary::SessionVersion(String::from("v1")));
        assert_eq!(
            check(&gate, &log),
            vocabulary::SessionStatus::Ready { participants }
        );
    }

    #[test]
    fn version_mismatch_when_header_version_differs() {
        let a = vocabulary::PeerId::from("a");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        let mut log = replica_sync::OpLog::<vocabulary::SessionEntry<u32>>::default();
        let key = replica_sync::LogEntryKey {
            lamport: 1,
            author: a,
            seq: 0,
        };
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: vocabulary::Author(0),
            },
            &replica_sync::LogEntry {
                key,
                action: vocabulary::SessionEntry::Header(vocabulary::SessionHeader {
                    version: vocabulary::SessionVersion(String::from("v1")),
                    participants,
                }),
            },
        );
        let gate = game_session::SessionGate::new(vocabulary::SessionVersion(String::from("v2")));
        assert_eq!(
            check(&gate, &log),
            vocabulary::SessionStatus::VersionMismatch {
                theirs: vocabulary::SessionVersion(String::from("v1")),
                mine: vocabulary::SessionVersion(String::from("v2")),
            }
        );
    }

    #[test]
    fn multiple_headers_when_second_header_exists() {
        let a = vocabulary::PeerId::from("a");
        let mut participants = BTreeSet::new();
        participants.insert(a.clone());
        let mut log = replica_sync::OpLog::<vocabulary::SessionEntry<u32>>::default();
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
        let header = vocabulary::SessionEntry::Header(vocabulary::SessionHeader {
            version: vocabulary::SessionVersion(String::from("v1")),
            participants,
        });
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: vocabulary::Author(0),
            },
            &replica_sync::LogEntry {
                key: first,
                action: header.clone(),
            },
        );
        log.apply(
            replica_sync::OpMeta {
                lamport: 2,
                author: vocabulary::Author(0),
            },
            &replica_sync::LogEntry {
                key: second,
                action: header,
            },
        );
        let gate = game_session::SessionGate::new(vocabulary::SessionVersion(String::from("v1")));
        assert_eq!(
            check(&gate, &log),
            vocabulary::SessionStatus::MultipleHeaders
        );
    }

    #[test]
    fn action_before_header_when_first_entry_is_action() {
        let a = vocabulary::PeerId::from("a");
        let mut log = replica_sync::OpLog::<vocabulary::SessionEntry<u32>>::default();
        let key = replica_sync::LogEntryKey {
            lamport: 1,
            author: a,
            seq: 0,
        };
        log.apply(
            replica_sync::OpMeta {
                lamport: 1,
                author: vocabulary::Author(0),
            },
            &replica_sync::LogEntry {
                key,
                action: vocabulary::SessionEntry::Action(7),
            },
        );
        let gate = game_session::SessionGate::new(vocabulary::SessionVersion(String::from("v1")));
        assert_eq!(
            check(&gate, &log),
            vocabulary::SessionStatus::ActionBeforeHeader
        );
    }
}
