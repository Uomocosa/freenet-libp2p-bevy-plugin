use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum NetworkParseError {
    #[error("unknown network `{raw}`, expected one of: mainnet, direct-dial, local, testnet")]
    UnknownNetwork { raw: String },
}
