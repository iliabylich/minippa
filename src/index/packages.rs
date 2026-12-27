use crate::index::Package;
use anyhow::{Context as _, Result, bail, ensure};
use camino::Utf8Path;

#[derive(Default)]
pub(crate) struct Packages {
    list: Vec<Package>,
}

impl Packages {
    pub(crate) fn scan(dir: &Utf8Path) -> Result<Self> {
        let mut packages = Self::default();

        for entry in dir.read_dir_utf8().context("failed to list data dir")? {
            let entry = entry.context("failed to read data dir entry")?;
            let path = entry.path();
            if path.extension() != Some("deb") {
                continue;
            }

            let package =
                Package::read(path).with_context(|| format!("failed to read {path:?}"))?;
            ensure!(
                entry.file_name() == package.filename,
                "{path:?} must be named {:?}, rename it",
                package.filename
            );
            if let (package, Some(existing)) = packages.insert(package) {
                bail!(
                    "both {} and {} contain package {} for {}",
                    existing.filename,
                    package.filename,
                    package.name,
                    package.arch
                );
            }
        }

        log::info!("Loaded {} packages", packages.len());
        Ok(packages)
    }

    pub(crate) fn insert(&mut self, package: Package) -> (&Package, Option<Package>) {
        match self.list.binary_search(&package) {
            Ok(idx) => {
                let previous = std::mem::replace(&mut self.list[idx], package);
                (&self.list[idx], Some(previous))
            }
            Err(idx) => {
                self.list.insert(idx, package);
                (&self.list[idx], None)
            }
        }
    }

    pub(crate) fn get_by_name(&self, name: &str) -> Vec<&Package> {
        self.list.iter().filter(|e| e.name == name).collect()
    }

    pub(crate) fn get_by_filename(&self, filename: &str) -> Option<&Package> {
        self.list.iter().find(|e| e.filename == filename)
    }

    pub(crate) fn values(&self) -> &[Package] {
        &self.list
    }

    pub(crate) fn len(&self) -> usize {
        self.list.len()
    }
}
