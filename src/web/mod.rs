mod errors;
mod templates;

use crate::index::{Index, make_install_script};
use anyhow::{Context as _, Result};
use askama::Template as _;
use axum::{
    Router,
    extract::{DefaultBodyLimit, Multipart, Path, State},
    http::HeaderMap,
    response::Html,
    routing::{get, post},
};
use camino::Utf8Path;
use errors::AppError;
use templates::{List, One};
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

#[derive(Clone)]
struct AppState {
    index: Index,
    token: String,
}

pub async fn serve(port: u16, index: Index, token: &str, static_dir: &Utf8Path) -> Result<()> {
    let state = AppState {
        index,
        token: token.to_string(),
    };

    let index_files = Router::new()
        .route("/Packages", get(packages_file))
        .route("/Release", get(release_file))
        .route("/Release.gpg", get(release_gpg_file))
        .route("/InRelease", get(in_release_file))
        .route("/public.gpg", get(public_key_file));

    let app = Router::new()
        .route("/upload", post(upload))
        .layer(DefaultBodyLimit::disable())
        .route("/status", get(async || "OK"))
        .route("/install.sh", get(install_sh))
        .route("/packages", get(list))
        .route("/packages/{name}", get(one))
        .merge(index_files.clone())
        .nest("/.", index_files)
        .fallback_service(ServeDir::new(static_dir))
        .with_state(state);

    const HOST: &str = "127.0.0.1";
    let listener = TcpListener::bind((HOST, port))
        .await
        .context("failed to bind")?;
    log::info!("Listening on http://{HOST}:{port}",);

    axum::serve(listener, app)
        .await
        .context("web server failed")
}

async fn upload(
    headers: HeaderMap,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<&'static str, AppError> {
    let given_token = headers
        .get("Token")
        .context("no Token header")?
        .to_str()
        .context("non-utf-8 Token header")?;

    if given_token != state.token {
        return Err(AppError(anyhow::anyhow!("invalid token")));
    }

    while let Some(field) = multipart
        .next_field()
        .await
        .context("failed to read multipart field")?
    {
        state.index.upload(field).await?;
    }

    Ok("Package has been successfully processed")
}

async fn install_sh(headers: HeaderMap) -> Result<String, String> {
    fn bash_err(message: &str) -> String {
        format!("echo \"{message}\"")
    }

    let host = headers
        .get("Host")
        .ok_or_else(|| bash_err("no Host given"))?
        .to_str()
        .map_err(|_| bash_err("non-utf8 Host header"))?;

    const PROTOCOL: &str = if cfg!(debug_assertions) {
        "http"
    } else {
        "https"
    };

    let base_url = format!("{PROTOCOL}://{host}");
    Ok(make_install_script(base_url))
}

async fn list(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let packages = state.index.list().await;
    let html = List { packages }
        .render()
        .context("failed to render template")?;
    Ok(Html(html))
}

async fn one(
    Path(name): Path<String>,
    State(state): State<AppState>,
) -> Result<Html<String>, AppError> {
    let package = state.index.find(&name).await.context("package not found")?;

    let html = One { package }
        .render()
        .context("failed to render template")?;
    Ok(Html(html))
}

async fn packages_file(State(state): State<AppState>) -> String {
    state.index.files().await.packages.clone()
}

async fn release_file(State(state): State<AppState>) -> String {
    state.index.files().await.release.clone()
}

async fn release_gpg_file(State(state): State<AppState>) -> String {
    state.index.files().await.release_gpg.clone()
}

async fn in_release_file(State(state): State<AppState>) -> String {
    state.index.files().await.in_release.clone()
}

async fn public_key_file(State(state): State<AppState>) -> String {
    state.index.public_key().to_string()
}
