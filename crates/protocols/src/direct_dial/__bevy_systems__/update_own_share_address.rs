use bevy::prelude::*;

use crate::direct_dial;
use crate::p2p;
use vocabulary;

pub fn update_own_share_address(
    local_peer: Res<vocabulary::LocalPeer>,
    observed_addr: Res<p2p::ObservedAddr>,
    mut share: ResMut<direct_dial::OwnShareAddress>,
) {
    let local_peer = local_peer.into_inner();
    let observed_addr = observed_addr.into_inner();
    let address = local_peer.as_ref().map(|me| {
        let observed: &[vocabulary::PeerAddr] =
            observed_addr.as_ref().map_or(&[], std::slice::from_ref);
        direct_dial::OwnAddress::from_own_peer(me, observed)
    });
    **share = address;
}
