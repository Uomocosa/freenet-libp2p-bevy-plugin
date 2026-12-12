use bevy::prelude::MessageWriter;

use crate::replica_sync;
use crate::spectator;
use vocabulary;

pub fn carry_out_network_output<S: replica_sync::traits::ReplicatedState>(
    machine: &spectator::Machine<S::Op>,
    slot: spectator::SpectateSlot,
    output: &spectator::state_machine::SpectateOutput<S::Op, Vec<u8>>,
    game: &spectator::SpectatorGame,
    network: &mut MessageWriter<vocabulary::NetCommand>,
) {
    use spectator::state_machine::SpectateOutput;
    use vocabulary::NetCommand;
    match output {
        SpectateOutput::Subscribe(topic) => {
            network.write(NetCommand::Subscribe {
                topic: topic.clone(),
            });
        }
        SpectateOutput::Unsubscribe(topic) => {
            network.write(NetCommand::Unsubscribe {
                topic: topic.clone(),
            });
        }
        SpectateOutput::WatchZone(zone) => {
            network.write(NetCommand::WatchZone { zone: zone.clone() });
        }
        SpectateOutput::UnwatchZone(zone) => {
            network.write(NetCommand::UnwatchZone { zone: zone.clone() });
        }
        SpectateOutput::GetHistoryRecord(id) => {
            network.write(NetCommand::GetHistoryRecord { id: id.clone() });
        }
        SpectateOutput::RequestSlice { from, index } => {
            let Some(zone) = machine.zone_of(slot) else {
                return;
            };
            network.write(NetCommand::FetchReplicaSlice {
                peer_id: from.clone(),
                zone: zone.clone(),
                index: *index,
            });
        }
        SpectateOutput::Publish(message) => {
            let Some(zone) = machine.zone_of(slot) else {
                return;
            };
            if let Ok(data) = bincode::serialize(message) {
                network.write(NetCommand::Publish {
                    topic: vocabulary::Topic::from_replica_sync(game, zone),
                    data,
                });
            }
        }
        SpectateOutput::PublishLease {
            zone,
            spectator: peer,
            until,
        } => {
            let message = replica_sync::ReplicaSyncTopicMessage::<S::Op>::SpectatorLease {
                zone: zone.clone(),
                spectator: peer.clone(),
                until: *until,
            };
            if let Ok(data) = bincode::serialize(&message) {
                network.write(NetCommand::Publish {
                    topic: vocabulary::Topic::from_replica_sync(game, zone),
                    data,
                });
            }
        }
        SpectateOutput::Merge(_)
        | SpectateOutput::Apply { .. }
        | SpectateOutput::RepairFinished => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::spectator;
    use crate::testing;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::*;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new();
        app.add_message::<vocabulary::NetCommand>();
        app.insert_resource(testing::machine());
        app.insert_resource(spectator::SpectatorGame(vocabulary::GameId::from("game")));
        let zone = vocabulary::ZoneName::from("zone");
        app.world_mut()
            .run_system_once_with(
                |input: In<spectator::state_machine::SpectateOutput<u8, Vec<u8>>>,
                 machine: Res<spectator::Machine<u8>>,
                 game: Res<spectator::SpectatorGame>,
                 mut network: MessageWriter<vocabulary::NetCommand>| {
                    let In(output) = input;
                    machine.carry_out_network_output::<testing::FakeMachineState>(
                        spectator::SpectateSlot::Preview,
                        &output,
                        &game,
                        &mut network,
                    );
                },
                spectator::state_machine::SpectateOutput::<u8, Vec<u8>>::WatchZone(zone.clone()),
            )
            .expect("run");
        assert_eq!(
            testing::written_messages::<vocabulary::NetCommand>(&mut app).expect("written"),
            vec![vocabulary::NetCommand::WatchZone { zone }]
        );
    }

    #[test]
    fn state_outputs_write_nothing() {
        let mut app = testing::TestApp::new();
        app.add_message::<vocabulary::NetCommand>();
        app.insert_resource(testing::machine());
        app.insert_resource(spectator::SpectatorGame(vocabulary::GameId::from("game")));
        app.world_mut()
            .run_system_once_with(
                |input: In<spectator::state_machine::SpectateOutput<u8, Vec<u8>>>,
                 machine: Res<spectator::Machine<u8>>,
                 game: Res<spectator::SpectatorGame>,
                 mut network: MessageWriter<vocabulary::NetCommand>| {
                    let In(output) = input;
                    machine.carry_out_network_output::<testing::FakeMachineState>(
                        spectator::SpectateSlot::Preview,
                        &output,
                        &game,
                        &mut network,
                    );
                },
                spectator::state_machine::SpectateOutput::<u8, Vec<u8>>::RepairFinished,
            )
            .expect("run");
        assert_eq!(
            testing::written_messages::<vocabulary::NetCommand>(&mut app).expect("written"),
            Vec::new()
        );
    }
}
