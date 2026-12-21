use crate::{deb::DebError, index::PackageError};

pub(crate) enum UploadError {
    InvalidPackage(DebError),
    Other(anyhow::Error),
}

impl From<anyhow::Error> for UploadError {
    fn from(err: anyhow::Error) -> Self {
        Self::Other(err)
    }
}

impl From<PackageError> for UploadError {
    fn from(err: PackageError) -> Self {
        match err {
            PackageError::InvalidDeb(err) => Self::InvalidPackage(err),
            PackageError::Io(err) => Self::Other(err.into()),
        }
    }
}
