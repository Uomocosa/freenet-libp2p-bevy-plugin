use crate::testing;
use freenet_libp2p_bevy_core::p2p;

pub fn block<Payload: p2p::traits::Message>(
    swarms: &mut testing::Swarms<Payload>,
    a: usize,
    b: usize,
) -> Result<&mut testing::Swarms<Payload>, String> {
    let a_peer = swarms.peer(a)?.id.clone();
    let b_peer = swarms.peer(b)?.id.clone();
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
    a_control.block_peer(&b_peer);
    b_control.block_peer(&a_peer);
    tracing::debug!(
        target: "testing",
        stage = "block",
        a,
        b,
        a_peer = ?a_peer,
        b_peer = ?b_peer,
        "blocked both directions"
    );
    Ok(swarms)
}

// no test_usage necessary
