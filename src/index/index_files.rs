use crate::{index::Packages, signing_key::SigningKey};
use anyhow::Result;
use chrono::Utc;
use sha2::{Digest as _, Sha256};

pub(crate) struct IndexFiles {
    pub(crate) packages: String,
    pub(crate) release: String,
    pub(crate) release_gpg: String,
    pub(crate) in_release: String,
}

impl IndexFiles {
    pub(crate) fn build(key: &SigningKey, packages: &Packages) -> Result<Self> {
        let mut packages = packages.values().collect::<Vec<_>>();
        packages.sort_unstable_by(|a, b| a.name.cmp(&b.name));
        let packages = packages
            .iter()
            .map(|package| package.packages_entry())
            .collect::<Vec<_>>()
            .join("\n");

        let release = format!(
            "Date: {}\nSHA256:\n {} {} Packages\n",
            Utc::now().to_rfc2822(),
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
