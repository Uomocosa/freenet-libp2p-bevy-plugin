use crate::identity;
use crate::sealing::{SealError, Sealed};

pub fn x25519_public_from_peer_id(
    peer_id: &identity::PeerId,
) -> Result<x25519_dalek::PublicKey, SealError> {
    let libp2p_peer_id: libp2p::identity::PeerId = peer_id
        .as_str()
        .parse()
        .map_err(|_| SealError::NotEd25519PeerId)?;
    let bytes = libp2p_peer_id.to_bytes();
    let digest = Sealed::identity_multihash_digest(&bytes).ok_or(SealError::NotEd25519PeerId)?;
    let public_key = libp2p::identity::PublicKey::try_decode_protobuf(digest)
        .map_err(|_| SealError::NotEd25519PeerId)?;
    let ed25519_public = public_key
        .try_into_ed25519()
        .map_err(|_| SealError::NotEd25519PeerId)?;
    let compressed = curve25519_dalek::edwards::CompressedEdwardsY(ed25519_public.to_bytes());
    let edwards_point = compressed.decompress().ok_or(SealError::NotEd25519PeerId)?;
    Ok(x25519_dalek::PublicKey::from(
        edwards_point.to_montgomery().to_bytes(),
    ))
}

#[cfg(test)]
mod tests {
    use crate::identity;
    use crate::sealing::Sealed;

    #[test]
    fn test_usage() {
        let keypair = libp2p::identity::Keypair::generate_ed25519();
        let peer_id = identity::PeerId::from(keypair.public().to_peer_id().to_string());
        let public = Sealed::x25519_public_from_peer_id(&peer_id).expect("x25519 public");
        assert_eq!(public.as_bytes().len(), 32);
    }
}
