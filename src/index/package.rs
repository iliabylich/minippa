use crate::{
    dpkg::{PackageArchitecture, PackageControl, PackageName, PackageVersion, get_package_info},
    index::sha256::sha256,
};
use anyhow::{Context as _, Result};
use camino::Utf8Path;
use chrono::{DateTime, Utc};
use std::{
    fs::File,
    io::{Seek as _, SeekFrom},
};

#[derive(Debug, Clone)]
pub(crate) struct Package {
    pub(crate) name: PackageName,
    pub(crate) version: PackageVersion,
    pub(crate) architecture: PackageArchitecture,
    pub(crate) filename: String,
    pub(crate) size: u64,
    pub(crate) sha256: String,
    pub(crate) uploaded_at: String,
    pub(crate) control: PackageControl,
}

impl Package {
    pub(crate) fn read(deb_path: &Utf8Path) -> Result<Self> {
        let mut file =
            File::open(deb_path).with_context(|| format!("failed to open {deb_path:?}"))?;
        let metadata = file
            .metadata()
            .with_context(|| format!("failed to get metadata of {deb_path:?}"))?;
        let mtime = metadata
            .modified()
            .with_context(|| format!("failed to get mtime of {deb_path:?}"))?;

        let (name, version, architecture, control) =
            get_package_info(&mut file).with_context(|| format!("failed to read {deb_path:?}"))?;
        file.seek(SeekFrom::Start(0))
            .with_context(|| format!("failed to rewind {deb_path:?}"))?;
        let sha256 = sha256(&mut file).with_context(|| format!("failed to hash {deb_path:?}"))?;

        Ok(Self {
            name,
            version,
            architecture,
            filename: deb_path
                .file_name()
                .with_context(|| format!("no file name in {deb_path:?}"))?
                .to_string(),
            size: metadata.len(),
            sha256,
            uploaded_at: DateTime::<Utc>::from(mtime).format("%v %T").to_string(),
            control,
        })
    }

    pub(crate) fn canonical_filename(&self) -> String {
        format!(
            "{}_{}_{}.deb",
            self.name,
            self.version.without_epoch(),
            self.architecture
        )
    }

    pub(crate) fn packages_entry(&self) -> String {
        format!(
            "{}\nFilename: ./{}\nSize: {}\nSHA256: {}\n",
            self.control, self.filename, self.size, self.sha256
        )
    }
}
