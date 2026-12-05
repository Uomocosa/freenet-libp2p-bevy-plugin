use crate::sealing;

pub fn x25519_static_secret_from_keypair(
    me: &libp2p::identity::Keypair,
) -> Result<x25519_dalek::StaticSecret, sealing::SealError> {
    let ed25519_keypair = me
        .clone()
        .try_into_ed25519()
        .map_err(|_| sealing::SealError::NotEd25519LocalKey)?;
    let seed: [u8; 32] = ed25519_keypair
        .secret()
        .as_ref()
        .try_into()
        .map_err(|_| sealing::SealError::NotEd25519LocalKey)?;
    let hash = <sha2::Sha512 as sha2::Digest>::digest(seed);
    let mut scalar_bytes = [0_u8; 32];
    let hash_prefix = hash
        .get(..32)
        .ok_or(sealing::SealError::NotEd25519LocalKey)?;
    scalar_bytes.copy_from_slice(hash_prefix);
    if let Some(first) = scalar_bytes.first_mut() {
        *first &= 0xf8;
    }
    if let Some(last) = scalar_bytes.last_mut() {
        *last &= 0x7f;
        *last |= 0x40;
    }
    Ok(x25519_dalek::StaticSecret::from(scalar_bytes))
}

#[cfg(test)]
mod tests {
    use crate::sealing::Sealed;

    #[test]
    fn test_usage() {
        let keypair = libp2p::identity::Keypair::generate_ed25519();
        let secret = Sealed::x25519_static_secret_from_keypair(&keypair).expect("secret");
        let public = x25519_dalek::PublicKey::from(&secret);
        assert_eq!(public.as_bytes().len(), 32);
    }
}
