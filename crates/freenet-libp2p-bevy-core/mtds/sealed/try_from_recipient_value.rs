use chacha20poly1305::aead::{Aead, KeyInit};
use serde::Serialize;

use crate::identity;
use crate::sealing::{SealError, Sealed};

pub fn try_from_recipient_value<T>(
    recipient: &identity::PeerId,
    value: &T,
    rng: &mut dyn rand_core::RngCore,
) -> Result<Sealed<T>, SealError>
where
    T: Serialize + for<'de> serde::Deserialize<'de>,
{
    let recipient_x25519 = Sealed::x25519_public_from_peer_id(recipient)?;
    let mut ephemeral_secret_bytes = [0_u8; 32];
    rng.fill_bytes(&mut ephemeral_secret_bytes);
    let ephemeral_secret = x25519_dalek::StaticSecret::from(ephemeral_secret_bytes);
    let ephemeral_public = x25519_dalek::PublicKey::from(&ephemeral_secret);
    let shared_secret = ephemeral_secret.diffie_hellman(&recipient_x25519);
    let symmetric_key =
        blake3::derive_key("freenet-libp2p-bevy sealed v1", shared_secret.as_bytes());
    let cipher = chacha20poly1305::ChaCha20Poly1305::new((&symmetric_key).into());
    let mut salt = [0_u8; 32];
    rng.fill_bytes(&mut salt);
    let mut nonce = [0_u8; 12];
    rng.fill_bytes(&mut nonce);
    let plaintext = bincode::serialize(value).map_err(|_| SealError::DecodeFailed)?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(&plaintext);
    hasher.update(&salt);
    let commitment = *hasher.finalize().as_bytes();
    let payload = bincode::serialize(&(&salt, &plaintext)).map_err(|_| SealError::DecodeFailed)?;
    let ciphertext = cipher
        .encrypt(
            chacha20poly1305::Nonce::from_slice(&nonce),
            payload.as_ref(),
        )
        .map_err(|_| SealError::DecryptFailed)?;
    Ok(Sealed {
        recipient: recipient.clone(),
        ephemeral_public: *ephemeral_public.as_bytes(),
        nonce,
        ciphertext,
        commitment,
        _value: std::marker::PhantomData,
    })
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
        let sealed =
            Sealed::try_from_recipient_value(&recipient_id, &1_u32, &mut TestRng(9)).expect("seal");
        assert_eq!(sealed.recipient, recipient_id);
    }
}
