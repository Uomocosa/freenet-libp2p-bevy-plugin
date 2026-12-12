use libp2p::kad::store::{MemoryStore, MemoryStoreConfig};
use libp2p::{StreamProtocol, dcutr, gossipsub, identify, kad, ping, relay, request_response};

use crate::swarm;
use crate::swarm::traits::SyncProtocol;
use leyline_protocols::p2p;

pub fn behaviour<Payload: vocabulary::GamePayload>(
    config: &swarm::RunnerConfig,
    kp: &libp2p::identity::Keypair,
    relay_client: relay::client::Behaviour,
) -> Result<swarm::Behaviour<Payload>, Box<dyn std::error::Error + Send + Sync>> {
    let peer_id = kp.public().to_peer_id();
    let mut kad_cfg = kad::Config::default();
    let Some(replication) = std::num::NonZeroUsize::new(8) else {
        return Err("invalid replication factor".into());
    };
    kad_cfg.set_replication_factor(replication);
    kad_cfg.set_max_packet_size(p2p::KADEMLIA_MAX_PACKET_BYTES);
    let store = MemoryStore::with_config(
        kp.public().to_peer_id(),
        MemoryStoreConfig {
            max_records: p2p::KADEMLIA_MAX_RECORDS,
            ..MemoryStoreConfig::default()
        },
    );
    let mut kademlia = kad::Behaviour::with_config(peer_id, store, kad_cfg);
    kademlia.set_mode(Some(kad::Mode::Server));
    let rr = request_response::Behaviour::with_codec(
        swarm::MessageCodec::<Payload>::default(),
        [(
            StreamProtocol::new("/global/1.0.0"),
            request_response::ProtocolSupport::Full,
        )],
        request_response::Config::default(),
    );
    let peer_exchange = request_response::Behaviour::with_codec(
        swarm::MessageCodec::<Vec<u8>>::default(),
        [(
            StreamProtocol::new("/global/pex/1.0.0"),
            request_response::ProtocolSupport::Full,
        )],
        request_response::Config::default(),
    );
    let replica_sync = request_response::Behaviour::with_codec(
        swarm::MessageCodec::<swarm::ReplicaWireRequest, swarm::ReplicaWireResponse>::default(),
        [(
            config
                .game
                .sync_protocol()
                .map_err(|error| format!("zone sync: {error}"))?,
            request_response::ProtocolSupport::Full,
        )],
        request_response::Config::default(),
    );
    let gossipsub = gossipsub::Behaviour::new(
        gossipsub::MessageAuthenticity::Signed(kp.clone()),
        config
            .gossipsub
            .config()
            .map_err(|e| format!("gossipsub: {e}"))?,
    )
    .map_err(|e| format!("gossipsub: {e}"))?;
    Ok(swarm::Behaviour {
        request_response: rr,
        peer_exchange,
        replica_sync,
        kademlia,
        identify: identify::Behaviour::new(identify::Config::new(
            "/global/id/1.0.0".to_string(),
            kp.public(),
        )),
        ping: ping::Behaviour::default(),
        gossipsub,
        relay: relay::Behaviour::new(peer_id, relay::Config::default()),
        relay_client,
        dcutr: dcutr::Behaviour::new(peer_id),
        mdns: config.mdns.mdns_behaviour(peer_id),
        block_list: libp2p::allow_block_list::Behaviour::default(),
    })
}

#[cfg(test)]
mod tests {
    use libp2p::identity::Keypair;

    use super::behaviour;
    use crate::plugin;
    use crate::swarm;
    use leyline_protocols::testing as protocols_testing;
    use vocabulary;

    #[test]
    fn test_usage() {
        let keypair = Keypair::generate_ed25519();
        let config = swarm::RunnerConfig {
            mode: plugin::TransportMode::Both,
            mdns: plugin::MdnsMode::Disabled,
            game: vocabulary::GameId::from("test"),
            gossipsub: plugin::GossipsubConfig::default(),
            ready_debounce: std::time::Duration::from_millis(250),
        };
        let (_transport, relay) = libp2p::relay::client::new(keypair.public().to_peer_id());
        let behaviour = behaviour::<protocols_testing::DummyMessage>(&config, &keypair, relay);
        assert!(behaviour.is_ok());
    }

    #[cfg(feature = "testing")]
    #[tokio::test]
    async fn a_dummy_message_round_trips_over_request_response() {
        use libp2p::request_response;
        use libp2p_swarm_test::SwarmExt;

        use crate::swarm::behaviour::BehaviourEvent;
        use crate::testing;

        let mut server = libp2p::Swarm::new_ephemeral_tokio(|kp| {
            testing::real_behaviour::<protocols_testing::DummyMessage>(&kp)
                .unwrap_or_else(|error| panic!("real behaviour: {error}"))
        });
        let mut client = libp2p::Swarm::new_ephemeral_tokio(|kp| {
            testing::real_behaviour::<protocols_testing::DummyMessage>(&kp)
                .unwrap_or_else(|error| panic!("real behaviour: {error}"))
        });
        server.listen().with_memory_addr_external().await;
        client.connect(&mut server).await;

        let request = protocols_testing::DummyMessage(7);
        let server_peer = *server.local_peer_id();
        let _request_id = client
            .behaviour_mut()
            .request_response
            .send_request(&server_peer, request.clone());

        let server_task = async {
            loop {
                match server.next_behaviour_event().await {
                    BehaviourEvent::RequestResponse(request_response::Event::Message {
                        message:
                            request_response::Message::Request {
                                request, channel, ..
                            },
                        ..
                    }) => {
                        server
                            .behaviour_mut()
                            .request_response
                            .send_response(channel, request.clone())
                            .expect("response");
                        return request;
                    }
                    _other => {}
                }
            }
        };

        let client_task = async {
            loop {
                match client.next_behaviour_event().await {
                    BehaviourEvent::RequestResponse(request_response::Event::Message {
                        message: request_response::Message::Response { response, .. },
                        ..
                    }) => return response,
                    _other => {}
                }
            }
        };

        let (seen_by_server, seen_by_client) = tokio::join!(server_task, client_task);
        assert_eq!(seen_by_server, protocols_testing::DummyMessage(7));
        assert_eq!(seen_by_client, protocols_testing::DummyMessage(7));
    }

    #[cfg(feature = "testing")]
    #[tokio::test]
    async fn a_full_replica_page_crosses_the_wire_intact() {
        use leyline_protocols::p2p;
        use libp2p::request_response;
        use libp2p_swarm_test::SwarmExt;

        use crate::swarm::behaviour::BehaviourEvent;
        use crate::testing;

        let mut server = libp2p::Swarm::new_ephemeral_tokio(|kp| {
            testing::real_behaviour::<protocols_testing::DummyMessage>(&kp)
                .unwrap_or_else(|error| panic!("real behaviour: {error}"))
        });
        let mut client = libp2p::Swarm::new_ephemeral_tokio(|kp| {
            testing::real_behaviour::<protocols_testing::DummyMessage>(&kp)
                .unwrap_or_else(|error| panic!("real behaviour: {error}"))
        });
        server.listen().with_memory_addr_external().await;
        client.connect(&mut server).await;

        let zone = vocabulary::ZoneName::from("zone");
        let page_data: Vec<u8> = (0..p2p::REPLICA_PAGE_BYTES)
            .map(|index| u8::try_from(index % 251).expect("byte"))
            .collect();
        let request = swarm::ReplicaWireRequest::Replica {
            zone: zone.clone(),
            page: 0,
        };
        let server_peer = *server.local_peer_id();
        let _request_id = client
            .behaviour_mut()
            .replica_sync
            .send_request(&server_peer, request);

        let expected_zone = zone.clone();
        let expected_data = page_data.clone();
        let server_task = async {
            loop {
                match server.next_behaviour_event().await {
                    BehaviourEvent::ReplicaSync(request_response::Event::Message {
                        message:
                            request_response::Message::Request {
                                request, channel, ..
                            },
                        ..
                    }) => {
                        assert_eq!(
                            request,
                            swarm::ReplicaWireRequest::Replica {
                                zone: expected_zone.clone(),
                                page: 0
                            }
                        );
                        let response = swarm::ReplicaWireResponse::Page {
                            zone: expected_zone.clone(),
                            page: 0,
                            total: 3,
                            data: expected_data.clone(),
                        };
                        server
                            .behaviour_mut()
                            .replica_sync
                            .send_response(channel, response)
                            .expect("response");
                        return expected_data.clone();
                    }
                    _other => {}
                }
            }
        };

        let client_task = async {
            loop {
                match client.next_behaviour_event().await {
                    BehaviourEvent::ReplicaSync(request_response::Event::Message {
                        message: request_response::Message::Response { response, .. },
                        ..
                    }) => return response,
                    _other => {}
                }
            }
        };

        let (served_data, received) = tokio::join!(server_task, client_task);
        assert_eq!(served_data.len(), p2p::REPLICA_PAGE_BYTES);
        match received {
            swarm::ReplicaWireResponse::Page {
                zone: received_zone,
                page,
                total,
                data,
            } => {
                assert_eq!(received_zone, zone);
                assert_eq!(page, 0);
                assert_eq!(total, 3);
                assert_eq!(data, served_data);
            }
            other => panic!("unexpected response: {other:?}"),
        }
    }

    #[cfg(feature = "testing")]
    #[tokio::test]
    async fn a_kademlia_record_put_on_one_swarm_is_found_on_the_other() {
        use libp2p::kad;
        use libp2p_swarm_test::SwarmExt;

        use crate::swarm::behaviour::BehaviourEvent;
        use crate::testing;

        let mut a = libp2p::Swarm::new_ephemeral_tokio(|kp| {
            testing::real_behaviour::<protocols_testing::DummyMessage>(&kp)
                .unwrap_or_else(|error| panic!("real behaviour: {error}"))
        });
        let mut b = libp2p::Swarm::new_ephemeral_tokio(|kp| {
            testing::real_behaviour::<protocols_testing::DummyMessage>(&kp)
                .unwrap_or_else(|error| panic!("real behaviour: {error}"))
        });
        let (a_addr, _) = a.listen().with_memory_addr_external().await;
        let (b_addr, _) = b.listen().with_memory_addr_external().await;
        let a_peer = *a.local_peer_id();
        let b_peer = *b.local_peer_id();
        a.behaviour_mut().kademlia.add_address(&b_peer, b_addr);
        b.behaviour_mut().kademlia.add_address(&a_peer, a_addr);
        a.connect(&mut b).await;

        let key = kad::RecordKey::new(&b"wire-test-key".to_vec());
        let value = vec![7u8; 1024];
        let record = kad::Record {
            key: key.clone(),
            value: value.clone(),
            publisher: None,
            expires: None,
        };
        a.behaviour_mut()
            .kademlia
            .put_record(record, kad::Quorum::One)
            .expect("put record");

        let put = async {
            loop {
                match a.next_behaviour_event().await {
                    BehaviourEvent::Kademlia(kad::Event::OutboundQueryProgressed {
                        result: kad::QueryResult::PutRecord(Ok(_)),
                        ..
                    }) => return,
                    BehaviourEvent::Kademlia(kad::Event::OutboundQueryProgressed {
                        result: kad::QueryResult::PutRecord(Err(error)),
                        ..
                    }) => panic!("put failed: {error:?}"),
                    _other => {}
                }
            }
        };
        let drive_b = async {
            loop {
                let _event = b.next_behaviour_event().await;
            }
        };
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            tokio::select! {
                () = put => {}
                () = drive_b => {}
            }
        })
        .await
        .expect("put timed out");

        let _query_id = b.behaviour_mut().kademlia.get_record(key.clone());
        let get = async {
            loop {
                match b.next_behaviour_event().await {
                    BehaviourEvent::Kademlia(kad::Event::OutboundQueryProgressed {
                        result:
                            kad::QueryResult::GetRecord(Ok(kad::GetRecordOk::FoundRecord(peer_record))),
                        ..
                    }) => return peer_record.record.value,
                    BehaviourEvent::Kademlia(kad::Event::OutboundQueryProgressed {
                        result: kad::QueryResult::GetRecord(Err(error)),
                        ..
                    }) => panic!("get failed: {error:?}"),
                    _other => {}
                }
            }
        };
        let drive_a = async {
            loop {
                let _event = a.next_behaviour_event().await;
            }
        };
        let found = tokio::time::timeout(std::time::Duration::from_secs(10), async {
            tokio::select! {
                value = get => value,
                () = drive_a => unreachable!("driver never completes"),
            }
        })
        .await
        .expect("get timed out");
        assert_eq!(found, value);
    }
}
