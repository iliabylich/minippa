mod authenticated;
mod error;
mod templates;

use crate::{index::Index, upload, web::error::WebError};
use anyhow::{Context as _, Result};
use authenticated::Authenticated;
use axum::{
    Router,
    body::Body,
    extract::{Path, Request, State},
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse as _, Response},
    routing::{get, post},
};
use camino::Utf8PathBuf;
use parking_lot::Mutex;
use std::sync::Arc;
use templates::{InstallScript, List, One};
use tokio::net::TcpListener;
use tower::ServiceExt as _;
use tower_http::services::ServeFile;

const DEBUG: bool = cfg!(debug_assertions);

#[derive(Clone)]
struct AppState {
    index: Arc<Mutex<Index>>,
    token: String,
    github_owner: Option<String>,
    dir: Utf8PathBuf,
}

pub async fn serve(
    port: u16,
    index: Index,
    token: String,
    github_owner: Option<String>,
    dir: Utf8PathBuf,
) -> Result<()> {
    let state = AppState {
        index: Arc::new(Mutex::new(index)),
        token,
        github_owner,
        dir,
    };

    let repository = Router::new()
        .route("/Packages", get(packages_file))
        .route("/Release", get(release_file))
        .route("/Release.gpg", get(release_gpg_file))
        .route("/InRelease", get(in_release_file))
        .route("/public.gpg", get(public_key_file))
        .route("/{filename}", get(deb_file));

    let app = Router::new()
        .route("/upload", post(upload))
        .route("/status", get(async || "OK"))
        .route("/install.sh", get(install_sh))
        .route("/packages", get(list))
        .route("/packages/{name}", get(one))
        .merge(repository.clone())
        .nest("/.", repository)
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
    _: Authenticated,
    State(state): State<AppState>,
    body: Body,
) -> Result<Response, WebError> {
    let tempfile = upload::receive(&state.dir, body.into_data_stream()).await?;
    state.index.lock().commit(tempfile)?;
    Ok("Package has been successfully processed".into_response())
}

async fn install_sh(headers: HeaderMap) -> Result<String, WebError> {
    const PROTOCOL: &str = if DEBUG { "http" } else { "https" };
    let host = headers
        .get("Host")
        .and_then(|host| host.to_str().ok())
        .ok_or(WebError::InvalidHostHeader)?;
    let base_url = format!("{PROTOCOL}://{host}");
    Ok(InstallScript::render(&base_url))
}

async fn list(State(state): State<AppState>) -> Html<String> {
    let state = state.index.lock();
    let packages = state.list();
    Html(List::render(packages))
}

async fn one(
    Path(name): Path<String>,
    State(state): State<AppState>,
) -> Result<Html<String>, WebError> {
    let state = state.index.lock();
    let packages = state.find(&name);
    if packages.is_empty() {
        return Err(WebError::NoPackage);
    }
    Ok(Html(One::render(&name, &packages)))
}

async fn packages_file(State(state): State<AppState>) -> String {
    state.index.lock().files.packages.clone()
}

async fn release_file(State(state): State<AppState>) -> String {
    state.index.lock().files.release.clone()
}

async fn release_gpg_file(State(state): State<AppState>) -> String {
    state.index.lock().files.release_gpg.clone()
}

async fn in_release_file(State(state): State<AppState>) -> String {
    state.index.lock().files.in_release.clone()
}

async fn public_key_file(State(state): State<AppState>) -> String {
    state.index.lock().public_key().to_string()
}

async fn deb_file(
    Path(filename): Path<String>,
    State(state): State<AppState>,
    request: Request,
) -> Response {
    let Some(deb_path) = state.index.lock().deb_path(&filename) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mime = "application/vnd.debian.binary-package"
        .parse()
        .expect("valid mime type");
    let Ok(response) = ServeFile::new_with_mime(deb_path, &mime)
        .oneshot(request)
        .await;
    response.into_response()
}
