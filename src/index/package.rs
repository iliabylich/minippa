use crate::{
    deb::{Control, DebError, get_package_info},
    index::sha256::sha256,
};
use camino::Utf8Path;
use jiff::Timestamp;
use std::{
    fs::File,
    io::{self, Seek as _, SeekFrom},
};

#[derive(Debug)]
pub(crate) struct Package {
    pub(crate) filename: String,
    pub(crate) uploaded_at: String,
    pub(crate) name: String,
    pub(crate) version: String,
    pub(crate) arch: String,
    pub(crate) control: String,
    pub(crate) packages_entry: String,
}

impl Package {
    pub(crate) fn read(deb_path: &Utf8Path) -> Result<Self, PackageError> {
        let mut file = File::open(deb_path)?;
        let metadata = file.metadata()?;
        let mtime = metadata.modified()?;
        let size = metadata.len();

        let Control {
            name,
            version,
            arch,
            content: control,
        } = get_package_info(&mut file)?;

        file.seek(SeekFrom::Start(0))?;
        let sha256 = sha256(&mut file)?;

        let filename = format!("{name}_{version}_{arch}.deb");
        let packages_entry =
            format!("{control}\nFilename: ./{filename}\nSize: {size}\nSHA256: {sha256}\n",);
        Ok(Self {
            filename,
            uploaded_at: Timestamp::try_from(mtime)
                .unwrap_or_else(|_| unreachable!())
                .strftime("%e-%b-%Y %T")
                .to_string(),
            name,
            version,
            arch,
            control,
            packages_entry,
        })
    }
}

impl PartialEq for Package {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.arch == other.arch
    }
}

impl Eq for Package {}

impl PartialOrd for Package {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Package {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.name
            .cmp(&other.name)
            .then_with(|| self.arch.cmp(&other.arch))
    }
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum PackageError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    InvalidDeb(#[from] DebError),
}
