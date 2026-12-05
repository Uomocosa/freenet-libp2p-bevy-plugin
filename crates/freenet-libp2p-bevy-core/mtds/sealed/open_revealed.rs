use chacha20poly1305::aead::{Aead, KeyInit};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::sealing::{Revealed, SealError, Sealed};

pub fn open_revealed<T>(
    sealed: &Sealed<T>,
    me: &libp2p::identity::Keypair,
) -> Result<Revealed<T>, SealError>
where
    T: Serialize + DeserializeOwned,
{
    let recipient_x25519 = Sealed::x25519_static_secret_from_keypair(me)?;
    let ephemeral_public = x25519_dalek::PublicKey::from(sealed.ephemeral_public);
    let shared_secret = recipient_x25519.diffie_hellman(&ephemeral_public);
    let symmetric_key =
        blake3::derive_key("freenet-libp2p-bevy sealed v1", shared_secret.as_bytes());
    let cipher = chacha20poly1305::ChaCha20Poly1305::new((&symmetric_key).into());
    let payload = cipher
        .decrypt(
            chacha20poly1305::Nonce::from_slice(&sealed.nonce),
            sealed.ciphertext.as_ref(),
        )
        .map_err(|_| SealError::DecryptFailed)?;
    let (salt, plaintext_bytes): ([u8; 32], Vec<u8>) =
        bincode::deserialize(&payload).map_err(|_| SealError::DecodeFailed)?;
    let value: T = bincode::deserialize(&plaintext_bytes).map_err(|_| SealError::DecodeFailed)?;
    Ok(Revealed { value, salt })
}

#[cfg(test)]
mod tests {
    use crate::identity;
    use crate::sealing::Sealed;

    #[test]
    fn test_usage() {
        struct TestRng(u64);
        impl rand_core::RngCore for TestRng {
            fn next_u32(&mut self) -> u32 {
                let bytes = self.next_u64().to_le_bytes();
                let mut out = [0_u8; 4];
                if let Some(src) = bytes.get(..4) {
                    out.copy_from_slice(src);
                }
                u32::from_le_bytes(out)
            }
            fn next_u64(&mut self) -> u64 {
                let Self(state) = self;
                *state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                *state
            }
            fn fill_bytes(&mut self, dest: &mut [u8]) {
                for chunk in dest.chunks_mut(8) {
                    let value = self.next_u64().to_le_bytes();
                    for (slot, byte) in chunk.iter_mut().zip(value.iter()) {
                        *slot = *byte;
                    }
                }
            }
            fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
                self.fill_bytes(dest);
                Ok(())
            }
        }
        impl rand_core::CryptoRng for TestRng {}

        let keypair = libp2p::identity::Keypair::generate_ed25519();
        let recipient_id = identity::PeerId::from(keypair.public().to_peer_id().to_string());
        let sealed = Sealed::try_from_recipient_value(&recipient_id, &5_u32, &mut TestRng(12))
            .expect("seal");
        let revealed = sealed.open_revealed(&keypair).expect("open");
        assert_eq!(revealed.value, 5_u32);
        assert!(sealed.verify_reveal(&revealed));
    }
}
