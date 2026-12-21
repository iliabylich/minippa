use crate::{deb::DebError, index::PackageError};

#[derive(Debug, thiserror::Error)]
pub(crate) enum UploadError {
    #[error(transparent)]
    InvalidPackage(#[from] DebError),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl From<PackageError> for UploadError {
    fn from(err: PackageError) -> Self {
        match err {
            PackageError::InvalidDeb(err) => Self::InvalidPackage(err),
            PackageError::Io(err) => Self::Other(err.into()),
        }
    }
}
