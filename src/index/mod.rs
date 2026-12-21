mod make_install_script;
mod package;
mod reindex;
mod sha256;
mod upload;

use crate::{dpkg::PackageName, signing_key::SigningKey};
use anyhow::{Context as _, Result, bail};
use camino::{Utf8Path, Utf8PathBuf};
use futures::Stream;
pub(crate) use make_install_script::make_install_script;
pub(crate) use package::Package;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;

type Packages = HashMap<PackageName, Package>;

#[derive(Clone)]
pub struct Index {
    dir: Utf8PathBuf,
    key: Arc<SigningKey>,
    packages: Arc<Mutex<Packages>>,
}

impl Index {
    pub fn new(dir: &Utf8Path, key: SigningKey) -> Result<Self> {
        let dir = dir.to_owned();
        std::fs::create_dir_all(&dir).context("failed to create data dir")?;
        let packages = scan(&dir)?;

        Ok(Self {
            dir,
            key: Arc::new(key),
            packages: Arc::new(Mutex::new(packages)),
        })
    }

    pub(crate) async fn upload<B, E>(&self, chunks: impl Stream<Item = Result<B, E>>) -> Result<()>
    where
        B: AsRef<[u8]>,
        E: std::error::Error + Send + Sync + 'static,
    {
        upload::upload(&self.dir, &self.key, &self.packages, chunks).await
    }

    pub(crate) async fn list(&self) -> Vec<Package> {
        let packages = self.packages.lock().await;
        let mut packages = packages.values().cloned().collect::<Vec<_>>();
        packages.sort_unstable_by(|a, b| a.name.cmp(&b.name));
        packages
    }

    pub(crate) async fn find(&self, name: &str) -> Option<Package> {
        let packages = self.packages.lock().await;
        packages.get(name).cloned()
    }
}

fn scan(dir: &Utf8Path) -> Result<Packages> {
    let mut packages = Packages::new();

    for entry in dir.read_dir_utf8().context("failed to list data dir")? {
        let entry = entry.context("failed to read data dir entry")?;
        let entry_path = entry.path();
        if entry_path.extension() != Some("deb") {
            continue;
        }

        let package = Package::read(entry_path)?;

        if let Some(existing) = packages.get(&package.name) {
            bail!(
                "both {} and {} contain package {}",
                existing.filename,
                package.filename,
                package.name
            );
        }
        packages.insert(package.name.clone(), package);
    }

    log::info!("Loaded {} packages", packages.len());
    Ok(packages)
}
