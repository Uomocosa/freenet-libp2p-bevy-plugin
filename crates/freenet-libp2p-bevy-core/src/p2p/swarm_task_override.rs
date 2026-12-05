use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::App;

use crate::identity;
use crate::p2p;
#[cfg(feature = "testing")]
use crate::testing;

#[derive(Debug, Clone)]
pub struct SwarmTaskOverride<Payload> {
    pub orchestrator_port: u16,
    pub peer: identity::Peer,
    pub marker: PhantomData<Payload>,
}

impl<Payload: p2p::traits::Message> p2p::traits::SwarmDriver<Payload>
    for SwarmTaskOverride<Payload>
{
    fn start(self: Box<Self>, ends: p2p::DriverEnds<Payload>, app: &mut App) {
        let handle =
            self.spawn_fake_swarm_task(ends.commands, ends.libp2p_commands, ends.events, ends.game);
        if let Some(mut handles) = app
            .world_mut()
            .get_resource_mut::<testing::FakeTaskHandles>()
        {
            handles.swarm = Some(handle);
        }
    }
}

#[atomic_delegates]
impl<Payload: p2p::traits::Message> SwarmTaskOverride<Payload> {
    pub(crate) fn spawn_fake_swarm_task(
        self,
        commands: tokio::sync::mpsc::UnboundedReceiver<p2p::Command<Payload>>,
        libp2p_commands: tokio::sync::mpsc::UnboundedReceiver<p2p::Libp2pCommand>,
        events: tokio::sync::mpsc::UnboundedSender<p2p::Event<Payload>>,
        game: identity::GameId,
    ) -> tokio::task::JoinHandle<()> {
    }
    pub(crate) fn track_zone_command(
        &self,
        command: &p2p::Libp2pCommand,
        subscriptions: &mut p2p::swarm_loop::ZoneSubscriptions,
    ) {
    }
    pub(crate) fn handle_server_event(
        &self,
        subscriptions: &p2p::swarm_loop::ZoneSubscriptions,
        event: p2p::Libp2pEvent,
        events: &tokio::sync::mpsc::UnboundedSender<p2p::Event<Payload>>,
    ) {
    }
    pub(crate) fn command_frame(
        &self,
        subscriptions: &mut p2p::swarm_loop::ZoneSubscriptions,
        events: &tokio::sync::mpsc::UnboundedSender<p2p::Event<Payload>>,
        cmd: p2p::Command<Payload>,
    ) -> Option<testing::FakeWireClientFrame> {
    }
    pub(crate) fn track_zone(
        command: &p2p::Libp2pCommand,
        subscriptions: &mut p2p::swarm_loop::ZoneSubscriptions,
    ) {
    }
    pub(crate) fn command_frame_for(
        subscriptions: &mut p2p::swarm_loop::ZoneSubscriptions,
        events: &tokio::sync::mpsc::UnboundedSender<p2p::Event<Payload>>,
        cmd: p2p::Command<Payload>,
    ) -> Option<testing::FakeWireClientFrame> {
    }
    pub(crate) fn server_event(
        subscriptions: &p2p::swarm_loop::ZoneSubscriptions,
        event: p2p::Libp2pEvent,
    ) -> p2p::Event<Payload> {
    }
}

#[cfg(test)]
mod tests {
    use super::SwarmTaskOverride;
    use crate::identity;

    #[test]
    fn test_usage() {
        let task_override = SwarmTaskOverride::<u8> {
            orchestrator_port: 4001,
            peer: identity::Peer {
                id: identity::PeerId::from("peer"),
                addrs: Vec::new(),
            },
            marker: std::marker::PhantomData,
        };
        assert_eq!(task_override.orchestrator_port, 4001);
    }
}
