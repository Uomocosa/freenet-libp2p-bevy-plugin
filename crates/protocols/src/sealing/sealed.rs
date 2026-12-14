use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;
use serde::{Deserialize, Serialize};

use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(serialize = "T: Serialize", deserialize = "T: Deserialize<'de>"))]
pub struct Sealed<T> {
    pub recipient: vocabulary::PeerId,
    pub ephemeral_public: [u8; 32],
    pub nonce: [u8; 12],
    pub ciphertext: Vec<u8>,
    pub commitment: [u8; 32],
    #[serde(skip)]
    pub(crate) _value: PhantomData<fn() -> T>,
}

#[derive(Debug, thiserror::Error)]
pub enum SealError {
    #[error("peer id is not an ed25519 identity multihash")]
    NotEd25519PeerId,
    #[error("local keypair is not ed25519")]
    NotEd25519LocalKey,
    #[error("ciphertext authentication failed")]
    DecryptFailed,
    #[error("decrypted payload could not be decoded")]
    DecodeFailed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revealed<T> {
    pub value: T,
    pub salt: [u8; 32],
}

#[atomic_delegates]
impl<T> Sealed<T>
where
    T: Serialize + for<'de> Deserialize<'de>,
{
    pub fn try_from_recipient_value(
        recipient: &vocabulary::PeerId,
        value: &T,
        rng: &mut dyn rand_core::RngCore,
    ) -> Result<Self, SealError> {
    }
}

#[atomic_delegates]
impl<T> Sealed<T>
where
    T: Serialize + for<'de> Deserialize<'de>,
{
    pub fn open(&self, me: &libp2p_identity::Keypair) -> Result<T, SealError> {}

    pub fn open_revealed(&self, me: &libp2p_identity::Keypair) -> Result<Revealed<T>, SealError> {}

    pub fn verify_reveal(&self, revealed: &Revealed<T>) -> bool {}
}

#[atomic_delegates]
impl Sealed<()> {
    pub(crate) fn x25519_public_from_peer_id(
        peer_id: &vocabulary::PeerId,
    ) -> Result<x25519_dalek::PublicKey, SealError> {
    }

    pub(crate) fn identity_multihash_digest(bytes: &[u8]) -> Option<&[u8]> {}

    pub(crate) fn x25519_static_secret_from_keypair(
        me: &libp2p_identity::Keypair,
    ) -> Result<x25519_dalek::StaticSecret, SealError> {
    }
}

#[cfg(test)]
mod tests {
    use super::Sealed;
    use crate::sealing::{Revealed, SealError};
    use vocabulary;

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

        fn keypair() -> libp2p_identity::Keypair {
            libp2p_identity::Keypair::generate_ed25519()
        }
        fn peer_id_of(keypair: &libp2p_identity::Keypair) -> vocabulary::PeerId {
            vocabulary::PeerId::from(keypair.public().to_peer_id().to_string())
        }

        let recipient = keypair();
        let recipient_id = peer_id_of(&recipient);
        let sealed = Sealed::try_from_recipient_value(&recipient_id, &42_u32, &mut TestRng(1))
            .expect("seal");
        let opened = sealed.open(&recipient).expect("open");
        assert_eq!(opened, 42_u32);

        let other = keypair();
        let sealed_to_recipient =
            Sealed::try_from_recipient_value(&recipient_id, &7_u32, &mut TestRng(2)).expect("seal");
        let wrong_open = sealed_to_recipient.open(&other);
        assert!(matches!(wrong_open, Err(SealError::DecryptFailed)));

        let mut tampered =
            Sealed::try_from_recipient_value(&recipient_id, &9_u32, &mut TestRng(3)).expect("seal");
        if let Some(first) = tampered.ciphertext.first_mut() {
            *first ^= 0xff;
        }
        let tampered_open = tampered.open(&recipient);
        assert!(matches!(tampered_open, Err(SealError::DecryptFailed)));

        let sealed_for_reveal =
            Sealed::try_from_recipient_value(&recipient_id, &11_u32, &mut TestRng(4))
                .expect("seal");
        let revealed = sealed_for_reveal.open_revealed(&recipient).expect("open");
        assert!(sealed_for_reveal.verify_reveal(&revealed));
        let wrong_value = Revealed {
            value: 12_u32,
            salt: revealed.salt,
        };
        assert!(!sealed_for_reveal.verify_reveal(&wrong_value));
        let wrong_salt = Revealed {
            value: 11_u32,
            salt: [9_u8; 32],
        };
        assert!(!sealed_for_reveal.verify_reveal(&wrong_salt));

        let first = Sealed::try_from_recipient_value(&recipient_id, &55_u32, &mut TestRng(5))
            .expect("seal");
        let second = Sealed::try_from_recipient_value(&recipient_id, &55_u32, &mut TestRng(6))
            .expect("seal");
        assert_ne!(first.ciphertext, second.ciphertext);
        assert_ne!(first.ephemeral_public, second.ephemeral_public);
        assert_eq!(first.open(&recipient).expect("open first"), 55_u32);
        assert_eq!(second.open(&recipient).expect("open second"), 55_u32);
    }
}
