use bevy::prelude::*;

use crate::peers;
use crate::replica_sync;
use vocabulary;

pub fn write_ops<Replica: replica_sync::traits::ReplicatedState>(
    mut writer: ResMut<replica_sync::PendingOps<Replica>>,
    mut clock: ResMut<replica_sync::LamportClock>,
    local_peer: Res<vocabulary::LocalPeer>,
    me_zones: Query<&peers::InZone, With<peers::Me>>,
    zone_names: Query<&vocabulary::ZoneName>,
    game: Res<replica_sync::SyncGame>,
    mut zone: ResMut<Replica>,
    mut commands: MessageWriter<vocabulary::NetCommand>,
) {
    let local_peer = local_peer.into_inner();
    let game = game.into_inner();
    let ops = writer.take_all();
    if ops.is_empty() {
        return;
    }
    let current = me_zones
        .iter()
        .next()
        .and_then(|in_zone| zone_names.get(**in_zone).ok())
        .cloned();
    let (Some(zone_name), Some(me)) = (current, (**local_peer).clone()) else {
        writer.restore(ops);
        return;
    };
    let author = vocabulary::Author::from(&me.id);
    let topic = vocabulary::Topic::from_replica_sync(game, &zone_name);
    for op in ops {
        let meta = vocabulary::OpMeta {
            lamport: clock.tick(),
            author,
        };
        zone.apply(meta, &op);
        let message = replica_sync::ReplicaSyncTopicMessage::ApplyThisOp {
            zone: zone_name.clone(),
            meta,
            op,
        };
        let Ok(data) = bincode::serialize(&message) else {
            continue;
        };
        commands.write(vocabulary::NetCommand::Publish {
            topic: topic.clone(),
            data,
        });
    }
}
