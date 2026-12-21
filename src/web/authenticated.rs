use crate::{
    github_oidc,
    web::{AppState, error::WebError},
};
use axum::{extract::FromRequestParts, http::request::Parts};

pub(crate) struct Authenticated;

impl FromRequestParts<AppState> for Authenticated {
    type Rejection = WebError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, WebError> {
        if let Some(jwt) = parts.headers.get("OIDC") {
            let jwt = jwt.to_str().map_err(|_| WebError::InvalidToken)?;
            let owner = state
                .github_owner
                .as_deref()
                .ok_or(WebError::InvalidToken)?;
            let jwks = github_oidc::fetch_jwks().await?;
            github_oidc::verify(jwt, &jwks, owner)?;
            Ok(Self)
        } else if let Some(token) = parts.headers.get("Token") {
            if token.as_bytes() != state.token.as_bytes() {
                return Err(WebError::InvalidToken);
            }
            Ok(Self)
        } else {
            Err(WebError::InvalidToken)
        }
    }
}
