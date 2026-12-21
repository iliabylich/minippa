mod make_install_script;
mod package;
mod upload;

use crate::dpkg::{PackageName, get_package_info};
use anyhow::{Context as _, Result, anyhow, bail};
pub(crate) use make_install_script::make_install_script;
pub(crate) use package::Package;
use std::{
    collections::HashMap,
    fs::File,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct Index {
    state: Arc<Mutex<State>>,
}

struct State {
    dir: PathBuf,
    packages: HashMap<PackageName, Package>,
}

impl Index {
    pub fn new(dir: &str) -> Result<Self> {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).context("failed to create data dir")?;
        let packages = scan(&dir)?;

        Ok(Self {
            state: Arc::new(Mutex::new(State { dir, packages })),
        })
    }

    pub(crate) async fn upload(&self, data: Vec<u8>) -> Result<()> {
        let mut state = self.state.lock().await;
        upload::upload(&mut state, data).await
    }

    pub(crate) async fn list(&self) -> Vec<Package> {
        let state = self.state.lock().await;
        let mut packages = state.packages.values().cloned().collect::<Vec<_>>();
        packages.sort_unstable_by(|a, b| a.name.cmp(&b.name));
        packages
    }

    pub(crate) async fn find(&self, name: &str) -> Option<Package> {
        let state = self.state.lock().await;
        state.packages.get(name).cloned()
    }
}

fn scan(dir: &Path) -> Result<HashMap<PackageName, Package>> {
    let mut packages = HashMap::<PackageName, Package>::new();

    for entry in std::fs::read_dir(dir).context("failed to list data dir")? {
        let entry = entry.context("failed to read data dir entry")?;
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "deb") {
            continue;
        }

        let filename = entry
            .file_name()
            .into_string()
            .map_err(|name| anyhow!("non-utf-8 filename {name:?}"))?;
        let file = File::open(&path).with_context(|| format!("failed to open {path:?}"))?;
        let mtime = file
            .metadata()
            .and_then(|metadata| metadata.modified())
            .with_context(|| format!("failed to get mtime of {path:?}"))?;
        let (name, version, _, control) =
            get_package_info(file).with_context(|| format!("failed to read {path:?}"))?;

        if let Some(existing) = packages.get(&name) {
            bail!(
                "both {} and {filename} contain package {name}",
                existing.filename
            );
        }
        let package = Package::new(name.clone(), version, control, filename, mtime);
        packages.insert(name, package);
    }

    log::info!("Loaded {} packages", packages.len());
    Ok(packages)
}
