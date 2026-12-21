use anyhow::{Context as _, Result};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, jwk::JwkSet};
use serde::Deserialize;
use std::time::Duration;

const ISSUER: &str = "https://token.actions.githubusercontent.com";
const JWKS_URL: &str = "https://token.actions.githubusercontent.com/.well-known/jwks";
const TIMEOUT: Duration = Duration::from_secs(10);

pub(crate) async fn fetch_jwks() -> Result<JwkSet> {
    reqwest::Client::builder()
        .timeout(TIMEOUT)
        .build()
        .context("failed to build HTTP client")?
        .get(JWKS_URL)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .context("failed to fetch GitHub JWKS")?
        .json()
        .await
        .context("failed to parse GitHub JWKS")
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum OidcError {
    #[error("invalid JWT: {0}")]
    Jwt(#[from] jsonwebtoken::errors::Error),
    #[error("unknown key id")]
    UnknownKey,
    #[error("repository owner {0} is not allowed")]
    WrongOwner(String),
}

#[derive(Deserialize)]
struct Claims {
    repository_owner: String,
}

pub(crate) fn verify(jwt: &str, jwks: &JwkSet, owner: &str) -> Result<(), OidcError> {
    let kid = jsonwebtoken::decode_header(jwt)?
        .kid
        .ok_or(OidcError::UnknownKey)?;
    let jwk = jwks.find(&kid).ok_or(OidcError::UnknownKey)?;

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_issuer(&[ISSUER]);
    validation.set_audience(&[format!("https://github.com/{owner}")]);
    let claims =
        jsonwebtoken::decode::<Claims>(jwt, &DecodingKey::from_jwk(jwk)?, &validation)?.claims;

    if claims.repository_owner != owner {
        return Err(OidcError::WrongOwner(claims.repository_owner));
    }
    Ok(())
}
