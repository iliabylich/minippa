use crate::deb::DebError;
use std::io;

#[derive(Debug, thiserror::Error)]
pub(crate) enum PackageError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    InvalidDeb(#[from] DebError),
}
