use crate::testing;
use vocabulary;

pub fn heal<Payload: vocabulary::GamePayload>(
    swarms: &mut testing::Swarms<Payload>,
    a: usize,
    b: usize,
) -> Result<&mut testing::Swarms<Payload>, String> {
    let a_peer = swarms.peer(a)?.clone();
    let b_peer = swarms.peer(b)?.clone();
    let a_control = swarms
        .apps
        .get(a)
        .and_then(|app| app.world().get_resource::<testing::TestControl>().cloned())
        .ok_or_else(|| format!("peer index {a} has no test control"))?;
    let b_control = swarms
        .apps
        .get(b)
        .and_then(|app| app.world().get_resource::<testing::TestControl>().cloned())
        .ok_or_else(|| format!("peer index {b} has no test control"))?;
    a_control.unblock_peer(&b_peer.id);
    b_control.unblock_peer(&a_peer.id);
    {
        let testing::Swarms { apps, .. } = &mut *swarms;
        let Some(a_app) = apps.get_mut(a) else {
            return Err(format!("peer index {a} is out of range"));
        };
        a_app
            .world_mut()
            .resource_mut::<vocabulary::EngineMailbox<Payload>>()
            .send(vocabulary::Outgoing::Net(vocabulary::NetCommand::Dial(
                b_peer.clone(),
            )));
        let Some(b_app) = apps.get_mut(b) else {
            return Err(format!("peer index {b} is out of range"));
        };
        b_app
            .world_mut()
            .resource_mut::<vocabulary::EngineMailbox<Payload>>()
            .send(vocabulary::Outgoing::Net(vocabulary::NetCommand::Dial(
                a_peer.clone(),
            )));
    }
    tracing::debug!(
        stage = "heal",
        a,
        b,
        a_peer = ?a_peer.id,
        b_peer = ?b_peer.id,
        "unblocked and redialed both directions"
    );
    Ok(swarms)
}

// no test_usage necessary
