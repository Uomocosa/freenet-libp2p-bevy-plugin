use crate::identity;
use crate::p2p;
use crate::testing;

pub struct LinkEnds<Payload: p2p::traits::Message> {
    pub outbox: Vec<p2p::Command<Payload>>,
    pub inbox: Vec<p2p::Event<Payload>>,
}

pub struct Endpoint<Payload: p2p::traits::Message> {
    pub link: testing::sim::Link<Payload>,
    pub game: identity::GameId,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NetworkLink {
    pub latency_steps: u32,
    pub is_partitioned: bool,
}
