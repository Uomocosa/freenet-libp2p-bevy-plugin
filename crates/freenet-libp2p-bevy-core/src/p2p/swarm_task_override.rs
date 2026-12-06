use std::marker::PhantomData;
use std::sync::Mutex;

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
    fn start(self: Box<Self>, game: identity::GameId, app: &mut App) {
        let ((commands, command_rx), (event_tx, event_rx)) = (
            tokio::sync::mpsc::unbounded_channel::<p2p::Command<Payload>>(),
            tokio::sync::mpsc::unbounded_channel::<p2p::Event<Payload>>(),
        );
        let handle = {
            app.insert_resource(p2p::Link::<Payload>(Box::new(p2p::TokioLink {
                commands,
                events: Mutex::new(Some(event_rx)),
            })));
            self.spawn_fake_swarm_task(command_rx, event_tx, game)
        };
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
        events: tokio::sync::mpsc::UnboundedSender<p2p::Event<Payload>>,
        game: identity::GameId,
    ) -> tokio::task::JoinHandle<()> {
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
        events: &mut Vec<p2p::Event<Payload>>,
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
        events: &mut Vec<p2p::Event<Payload>>,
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
