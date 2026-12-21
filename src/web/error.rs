use axum::{http::StatusCode, response::IntoResponse};

use crate::{github_oidc::OidcError, index::UploadError};

#[derive(Debug, thiserror::Error)]
pub(crate) enum WebError {
    #[error(transparent)]
    Upload(#[from] UploadError),
    #[error(transparent)]
    Oidc(#[from] OidcError),
    #[error(transparent)]
    Unknown(#[from] anyhow::Error),
    #[error("invalid Host header")]
    InvalidHostHeader,
    #[error("no package")]
    NoPackage,
    #[error("invalid token")]
    InvalidToken,
}

impl IntoResponse for WebError {
    fn into_response(self) -> axum::response::Response {
        match self {
            Self::Upload(UploadError::InvalidPackage(err)) => {
                log::warn!("Rejected upload: {err}");
                (StatusCode::BAD_REQUEST, format!("invalid package: {err}")).into_response()
            }
            Self::Upload(UploadError::Other(err)) | Self::Unknown(err) => {
                log::error!("{err:?}");
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
            Self::Oidc(_err) => (StatusCode::UNAUTHORIZED, "invalid token").into_response(),
            Self::InvalidHostHeader => {
                (StatusCode::BAD_REQUEST, "invalid Host header").into_response()
            }
            Self::NoPackage => (StatusCode::NOT_FOUND, "package not found").into_response(),
            Self::InvalidToken => (StatusCode::UNAUTHORIZED, "invalid token").into_response(),
        }
    }
}
