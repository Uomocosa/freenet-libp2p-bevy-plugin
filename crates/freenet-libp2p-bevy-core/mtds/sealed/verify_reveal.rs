use serde::Serialize;

use crate::sealing::{Revealed, Sealed};

pub fn verify_reveal<T>(sealed: &Sealed<T>, revealed: &Revealed<T>) -> bool
where
    T: Serialize + for<'de> serde::Deserialize<'de>,
{
    let Ok(plaintext) = bincode::serialize(&revealed.value) else {
        return false;
    };
    let mut hasher = blake3::Hasher::new();
    hasher.update(&plaintext);
    hasher.update(&revealed.salt);
    let commitment = *hasher.finalize().as_bytes();
    commitment == sealed.commitment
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
        let sealed = Sealed::try_from_recipient_value(&recipient_id, &8_u32, &mut TestRng(13))
            .expect("seal");
        let revealed = sealed.open_revealed(&keypair).expect("open");
        assert!(sealed.verify_reveal(&revealed));
    }
}
