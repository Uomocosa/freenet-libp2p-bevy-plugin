use derive_more::Deref;
use libp2p::StreamProtocol;
use libp2p::request_response::Codec;

use freenet_libp2p_bevy_core::p2p;

#[derive(Clone, Debug, Deref)]
pub struct MessageCodec<Req, Resp = Req>(std::marker::PhantomData<(Req, Resp)>);

impl<Req, Resp> Default for MessageCodec<Req, Resp> {
    fn default() -> Self {
        Self(std::marker::PhantomData)
    }
}

#[async_trait::async_trait]
impl<Req: p2p::traits::Message, Resp: p2p::traits::Message> Codec for MessageCodec<Req, Resp> {
    type Protocol = StreamProtocol;
    type Request = Req;
    type Response = Resp;

    async fn read_request<T>(
        &mut self,
        _: &StreamProtocol,
        io: &mut T,
    ) -> std::io::Result<Self::Request>
    where
        T: futures::AsyncRead + Unpin + Send,
    {
        let mut buf = Vec::new();
        futures::AsyncReadExt::read_to_end(io, &mut buf).await?;
        bincode::deserialize(&buf)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    async fn read_response<T>(
        &mut self,
        _: &StreamProtocol,
        io: &mut T,
    ) -> std::io::Result<Self::Response>
    where
        T: futures::AsyncRead + Unpin + Send,
    {
        let mut buf = Vec::new();
        futures::AsyncReadExt::read_to_end(io, &mut buf).await?;
        bincode::deserialize(&buf)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    async fn write_request<T>(
        &mut self,
        _: &StreamProtocol,
        io: &mut T,
        req: Self::Request,
    ) -> std::io::Result<()>
    where
        T: futures::AsyncWrite + Unpin + Send,
    {
        let bytes = bincode::serialize(&req)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        futures::AsyncWriteExt::write_all(io, &bytes).await?;
        futures::AsyncWriteExt::close(io).await
    }

    async fn write_response<T>(
        &mut self,
        _: &StreamProtocol,
        io: &mut T,
        res: Self::Response,
    ) -> std::io::Result<()>
    where
        T: futures::AsyncWrite + Unpin + Send,
    {
        let bytes = bincode::serialize(&res)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        futures::AsyncWriteExt::write_all(io, &bytes).await?;
        futures::AsyncWriteExt::close(io).await
    }
}

#[cfg(test)]
mod tests {
    use freenet_libp2p_bevy_core::testing as core_testing;

    use super::MessageCodec;

    #[test]
    fn test_usage() {
        let _c = MessageCodec::<core_testing::DummyMessage>::default();
    }

    #[cfg(feature = "testing")]
    #[tokio::test]
    async fn a_replica_page_one_byte_over_page_size_crosses_the_wire_intact() {
        use freenet_libp2p_bevy_core::identity;
        use freenet_libp2p_bevy_core::p2p;
        use libp2p::request_response;
        use libp2p_swarm_test::SwarmExt;

        use crate::swarm;
        use crate::swarm::behaviour::BehaviourEvent;
        use crate::testing;

        let mut server = libp2p::Swarm::new_ephemeral_tokio(|kp| {
            testing::real_behaviour::<core_testing::DummyMessage>(&kp)
                .unwrap_or_else(|error| panic!("real behaviour: {error}"))
        });
        let mut client = libp2p::Swarm::new_ephemeral_tokio(|kp| {
            testing::real_behaviour::<core_testing::DummyMessage>(&kp)
                .unwrap_or_else(|error| panic!("real behaviour: {error}"))
        });
        server.listen().with_memory_addr_external().await;
        client.connect(&mut server).await;

        let zone = identity::ZoneName::from("zone");
        let page_data: Vec<u8> = (0..=p2p::REPLICA_PAGE_BYTES)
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
                            total: 1,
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
                    BehaviourEvent::ReplicaSync(request_response::Event::OutboundFailure {
                        error,
                        ..
                    }) => panic!("outbound failure: {error:?}"),
                    BehaviourEvent::ReplicaSync(request_response::Event::InboundFailure {
                        error,
                        ..
                    }) => panic!("inbound failure: {error:?}"),
                    _other => {}
                }
            }
        };

        let (served_data, received) = tokio::join!(server_task, client_task);
        assert_eq!(served_data.len(), p2p::REPLICA_PAGE_BYTES + 1);
        match received {
            swarm::ReplicaWireResponse::Page { data, .. } => {
                assert_eq!(data.len(), p2p::REPLICA_PAGE_BYTES + 1);
                assert_eq!(data, served_data);
            }
            other => panic!("unexpected response: {other:?}"),
        }
    }
}
