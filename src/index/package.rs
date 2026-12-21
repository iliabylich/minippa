use crate::{
    deb::{Control, get_package_info},
    index::{PackageError, sha256::sha256},
};
use camino::Utf8Path;
use chrono::{DateTime, Utc};
use std::{
    fs::File,
    io::{Seek as _, SeekFrom},
};

#[derive(Debug, Clone)]
pub(crate) struct Package {
    pub(crate) filename: String,
    pub(crate) size: u64,
    pub(crate) uploaded_at: String,
    pub(crate) control: Control,
    pub(crate) packages_entry: String,
}

impl Package {
    pub(crate) fn read(deb_path: &Utf8Path, filename: Option<&str>) -> Result<Self, PackageError> {
        let mut file = File::open(deb_path)?;
        let metadata = file.metadata()?;
        let mtime = metadata.modified()?;

        let control = get_package_info(&mut file)?;
        file.seek(SeekFrom::Start(0))?;
        let sha256 = sha256(&mut file)?;

        let filename = match filename {
            Some(filename) => filename.to_string(),
            None => {
                let version = control
                    .version
                    .split_once(':')
                    .map_or(control.version.as_str(), |(_, version)| version);
                format!("{}_{version}_{}.deb", control.name, control.arch)
            }
        };
        let size = metadata.len();
        let packages_entry = format!(
            "{}\nFilename: ./{filename}\nSize: {size}\nSHA256: {sha256}\n",
            control.content
        );
        Ok(Self {
            filename,
            size,
            uploaded_at: DateTime::<Utc>::from(mtime).format("%v %T").to_string(),
            control,
            packages_entry,
        })
    }
}
