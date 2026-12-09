use bincode::Options;
use derive_more::Deref;
use futures::AsyncReadExt;
use futures::AsyncWriteExt;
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

    #[rustfmt::skip]
    async fn read_request<T>(&mut self, _: &StreamProtocol, io: &mut T) -> std::io::Result<Self::Request>
    where T: futures::AsyncRead + Unpin + Send,
    { Self::read_capped_message(io).await }

    #[rustfmt::skip]
    async fn read_response<T>(&mut self, _: &StreamProtocol, io: &mut T) -> std::io::Result<Self::Response>
    where T: futures::AsyncRead + Unpin + Send,
    { Self::read_capped_message(io).await }

    #[rustfmt::skip]
    async fn write_request<T>(&mut self, _: &StreamProtocol, io: &mut T, req: Self::Request) -> std::io::Result<()>
    where T: futures::AsyncWrite + Unpin + Send,
    { Self::write_capped_message(io, &req).await }

    #[rustfmt::skip]
    async fn write_response<T>(&mut self, _: &StreamProtocol, io: &mut T, res: Self::Response) -> std::io::Result<()>
    where T: futures::AsyncWrite + Unpin + Send,
    { Self::write_capped_message(io, &res).await }
}

impl<Req, Resp> MessageCodec<Req, Resp> {
    pub(crate) async fn read_capped_message<T, M>(io: &mut T) -> std::io::Result<M>
    where
        T: futures::AsyncRead + Unpin + Send,
        M: p2p::traits::Message,
    {
        let mut buf = Vec::new();
        Self::read_capped_bytes(io, &mut buf).await?;
        Self::decode_capped_message(&buf)
    }

    pub(crate) async fn read_capped_bytes<T>(io: &mut T, buf: &mut Vec<u8>) -> std::io::Result<()>
    where
        T: futures::AsyncRead + Unpin + Send,
    {
        let limit = u64::try_from(p2p::MAX_WIRE_MESSAGE_BYTES)
            .unwrap_or(u64::MAX)
            .saturating_add(1);
        io.take(limit).read_to_end(buf).await?;
        if buf.len() > p2p::MAX_WIRE_MESSAGE_BYTES {
            Err(std::io::Error::from(std::io::ErrorKind::InvalidData))
        } else {
            Ok(())
        }
    }

    pub(crate) fn decode_capped_message<M>(bytes: &[u8]) -> std::io::Result<M>
    where
        M: p2p::traits::Message,
    {
        let options = bincode::DefaultOptions::new()
            .with_fixint_encoding()
            .allow_trailing_bytes()
            .with_limit(u64::try_from(p2p::MAX_WIRE_MESSAGE_BYTES).unwrap_or(u64::MAX));
        options
            .deserialize(bytes)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
    }

    pub(crate) fn encode_capped_message<M>(message: &M) -> std::io::Result<Vec<u8>>
    where
        M: p2p::traits::Message,
    {
        let bytes = bincode::serialize(message)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        if bytes.len() > p2p::MAX_WIRE_MESSAGE_BYTES {
            Err(std::io::Error::from(std::io::ErrorKind::InvalidData))
        } else {
            Ok(bytes)
        }
    }

    pub(crate) async fn write_capped_message<T, M>(io: &mut T, message: &M) -> std::io::Result<()>
    where
        T: futures::AsyncWrite + Unpin + Send,
        M: p2p::traits::Message,
    {
        let bytes = Self::encode_capped_message(message)?;
        io.write_all(&bytes).await?;
        io.close().await
    }
}

#[cfg(test)]
mod tests {
    use freenet_libp2p_bevy_core::p2p;
    use freenet_libp2p_bevy_core::testing as core_testing;
    use libp2p::StreamProtocol;
    use libp2p::request_response::Codec;

    use super::MessageCodec;

    #[test]
    fn test_usage() {
        let _c = MessageCodec::<core_testing::DummyMessage>::default();
    }

    #[cfg(feature = "testing")]
    #[tokio::test]
    async fn a_replica_page_one_byte_over_page_size_crosses_the_wire_intact() {
        use freenet_libp2p_bevy_core::identity;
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

    #[tokio::test]
    async fn messages_over_the_cap_are_rejected_on_read_and_write() {
        let protocol = StreamProtocol::new("/global/1.0.0");
        let mut codec = MessageCodec::<Vec<u8>>::default();
        let oversized = vec![0u8; p2p::MAX_WIRE_MESSAGE_BYTES.saturating_add(1)];

        let error = codec
            .read_request(
                &protocol,
                &mut futures::io::Cursor::new(oversized.as_slice()),
            )
            .await
            .expect_err("oversized request must be rejected");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);

        let error = codec
            .read_response(
                &protocol,
                &mut futures::io::Cursor::new(oversized.as_slice()),
            )
            .await
            .expect_err("oversized response must be rejected");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);

        let mut sink = futures::io::Cursor::new(Vec::new());
        let error = codec
            .write_response(&protocol, &mut sink, oversized)
            .await
            .expect_err("oversized response must not be written");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        assert_eq!(sink.into_inner(), Vec::<u8>::new());
    }

    #[tokio::test]
    async fn a_tiny_message_claiming_a_huge_vec_is_rejected() {
        let protocol = StreamProtocol::new("/global/1.0.0");
        let prefix = bincode::serialize(&u64::MAX).expect("length prefix");
        let mut codec = MessageCodec::<Vec<u8>>::default();

        let error = codec
            .read_response(&protocol, &mut futures::io::Cursor::new(prefix))
            .await
            .expect_err("a tiny message claiming a huge Vec must be rejected");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    }
}
