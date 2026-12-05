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
