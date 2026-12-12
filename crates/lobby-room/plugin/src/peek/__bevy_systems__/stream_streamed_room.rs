use bevy::prelude::*;

use crate::discovery;
use crate::peek;
use crate::spectator;
use crate::ui;

use ui::discovery::StreamedRoom;
use vocabulary;

pub fn stream_streamed_room(
    streamed: Option<Res<StreamedRoom>>,
    discovery: Option<Res<discovery::state_machine::DiscoveryState>>,
    game: Option<Res<peek::RoomPeekGame>>,
    mut started_room: Local<Option<discovery::RoomName>>,
    mut spectate: MessageWriter<spectator::SpectateCommand>,
    network: Option<MessageWriter<vocabulary::NetCommand>>,
) {
    let Some(streamed) = streamed else {
        return;
    };
    let Some(room) = (**streamed).clone() else {
        if started_room.is_none() {
            return;
        }
        *started_room = None;
        spectate.write(spectator::SpectateCommand::Stop {
            slot: spectator::SpectateSlot::Stream,
        });
        return;
    };
    if started_room.as_ref() == Some(&room) {
        return;
    }
    let (Some(state), Some(game)) = (discovery.map(Res::into_inner), game.map(Res::into_inner))
    else {
        return;
    };
    let Some(room_record) = state.lobby.get(&room) else {
        return;
    };
    let history_prefix = vocabulary::HistoryKeyPrefix::new(game, &room, room_record.created_at);
    *started_room = Some(room.clone());
    if let Some(mut network) = network
        && let Some(member) = room_record.rendezvous_preview_dial(&state.me.id)
    {
        tracing::debug!(
            target: "peek",
            room = %room.as_str(),
            peer = %member.peer.id.as_str(),
            "stream: announcing and dialing rendezvous member"
        );
        network.write(vocabulary::NetCommand::AddReachablePeer(
            member.peer.clone(),
        ));
        network.write(vocabulary::NetCommand::Dial(member.peer.clone()));
    }
    spectate.write(spectator::SpectateCommand::Start {
        slot: spectator::SpectateSlot::Stream,
        zone: (*room).clone(),
        history_prefix,
    });
}
