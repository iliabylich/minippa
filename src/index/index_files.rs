use crate::{index::Packages, signing_key::SigningKey};
use anyhow::Result;
use jiff::Timestamp;
use sha2::{Digest as _, Sha256};

pub(crate) struct IndexFiles {
    pub(crate) packages: String,
    pub(crate) release: String,
    pub(crate) release_gpg: String,
    pub(crate) in_release: String,
}

impl IndexFiles {
    pub(crate) fn build(key: &SigningKey, packages: &Packages) -> Result<Self> {
        let packages = packages
            .values()
            .iter()
            .map(|package| package.packages_entry.as_str())
            .collect::<Vec<_>>()
            .join("\n");

        let release = format!(
            "Date: {}\nSHA256:\n {} {} Packages\n",
            Timestamp::now().strftime("%a, %d %b %Y %H:%M:%S %z"),
            hex::encode(Sha256::digest(&packages)),
            packages.len()
        );

        Ok(Self {
            release_gpg: key.sign_detached(release.as_bytes())?,
            in_release: key.sign_inline(&release)?,
            packages,
            release,
        })
    }
}
