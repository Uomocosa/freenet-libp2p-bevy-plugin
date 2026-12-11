use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum TransportModeParseError {
    #[error("unknown transport mode `{raw}`")]
    UnknownTransportMode { raw: String },
}
