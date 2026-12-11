use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error(transparent)]
    Freenet(#[from] leyline_freenet::ClientError),
    #[error(transparent)]
    RoomSize(#[from] lobby_room_shared::RoomSizeError),
}

#[rustfmt::skip]
impl From<bincode::Error> for Error {
    fn from(error: bincode::Error) -> Self { Self::Freenet(leyline_freenet::ClientError::from(error)) }
}
