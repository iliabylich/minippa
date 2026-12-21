mod index_files;
mod make_install_script;
mod package;
mod package_error;
mod packages;
mod sha256;
mod state;
mod upload;
mod upload_error;

use crate::signing_key::SigningKey;
use anyhow::{Context as _, Result, bail};
use camino::{Utf8Path, Utf8PathBuf};
use futures::Stream;
use index_files::IndexFiles;
pub(crate) use make_install_script::make_install_script;
pub(crate) use package::Package;
pub(crate) use package_error::PackageError;
use packages::Packages;
use parking_lot::Mutex;
use state::State;
use std::sync::Arc;
pub(crate) use upload_error::UploadError;

#[derive(Clone)]
pub struct Index {
    dir: Utf8PathBuf,
    key: Arc<SigningKey>,
    public_key: Arc<str>,
    state: Arc<Mutex<State>>,
}

impl Index {
    pub fn new(dir: &Utf8Path, key: SigningKey) -> Result<Self> {
        let dir = dir.to_owned();
        std::fs::create_dir_all(&dir).context("failed to create data dir")?;
        let packages = scan(&dir)?;
        let files = IndexFiles::build(&key, &packages)?;

        Ok(Self {
            dir,
            public_key: key.public_key()?.into(),
            key: Arc::new(key),
            state: Arc::new(Mutex::new(State {
                packages,
                files: Arc::new(files),
            })),
        })
    }

    pub(crate) async fn upload<B, E>(
        &self,
        chunks: impl Stream<Item = Result<B, E>>,
    ) -> Result<(), UploadError>
    where
        B: AsRef<[u8]>,
        E: std::error::Error + Send + Sync + 'static,
    {
        let tempfile = upload::receive(&self.dir, chunks).await?;
        let index = self.clone();
        tokio::task::spawn_blocking(move || {
            upload::commit(&index.dir, &index.key, &index.state, tempfile)
        })
        .await
        .context("upload task failed")?
    }

    pub(crate) fn files(&self) -> Arc<IndexFiles> {
        self.state.lock().files.clone()
    }

    pub(crate) fn public_key(&self) -> &str {
        &self.public_key
    }

    pub(crate) fn deb_path(&self, filename: &str) -> Option<Utf8PathBuf> {
        let state = self.state.lock();
        state
            .packages
            .get_by_filename(filename)
            .map(|package| self.dir.join(&package.filename))
    }

    pub(crate) fn list(&self) -> Vec<Package> {
        let state = self.state.lock();
        state.packages.values().cloned().collect()
    }

    pub(crate) fn find(&self, name: &str) -> Option<Package> {
        let state = self.state.lock();
        state.packages.get_by_name(name).cloned()
    }
}

fn scan(dir: &Utf8Path) -> Result<Packages> {
    let mut packages = Packages::default();

    for entry in dir.read_dir_utf8().context("failed to list data dir")? {
        let entry = entry.context("failed to read data dir entry")?;
        let entry_path = entry.path();
        if entry_path.extension() != Some("deb") {
            continue;
        }

        let package = Package::read(entry_path, Some(entry.file_name()))
            .with_context(|| format!("failed to read {entry_path:?}"))?;
        let filename = package.filename.clone();

        if let Some(existing) = packages.insert(package) {
            bail!(
                "both {} and {filename} contain package {}",
                existing.filename,
                existing.control.name
            );
        }
    }

    log::info!("Loaded {} packages", packages.len());
    Ok(packages)
}
