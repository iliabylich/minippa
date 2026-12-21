mod index_files;
mod package;
mod packages;
mod sha256;
mod upload;
mod upload_error;

use crate::signing_key::SigningKey;
use anyhow::{Context as _, Result};
use async_tempfile::TempFile;
use camino::Utf8PathBuf;
use index_files::IndexFiles;
pub(crate) use package::{Package, PackageError};
use packages::Packages;
pub(crate) use upload_error::UploadError;

pub struct Index {
    dir: Utf8PathBuf,
    pub(crate) key: SigningKey,
    packages: Packages,
    pub(crate) files: IndexFiles,
}

impl Index {
    pub fn new(dir: Utf8PathBuf, key: SigningKey) -> Result<Self> {
        std::fs::create_dir_all(&dir).context("failed to create data dir")?;
        let packages = Packages::scan(&dir)?;
        let files = IndexFiles::build(&key, &packages)?;

        Ok(Self {
            dir,
            key,
            packages,
            files,
        })
    }

    pub(crate) fn commit(&mut self, tempfile: TempFile) -> Result<(), UploadError> {
        upload::commit(
            &self.dir,
            &self.key,
            &mut self.packages,
            &mut self.files,
            tempfile,
        )
    }

    pub(crate) fn public_key(&self) -> &str {
        &self.key.public
    }

    pub(crate) fn deb_path(&self, filename: &str) -> Option<Utf8PathBuf> {
        self.packages
            .get_by_filename(filename)
            .map(|package| self.dir.join(&package.filename))
    }

    pub(crate) fn list(&self) -> &[Package] {
        self.packages.values()
    }

    pub(crate) fn find(&self, name: &str) -> Option<&Package> {
        self.packages.get_by_name(name)
    }
}
