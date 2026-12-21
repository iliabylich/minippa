use anyhow::{Result, ensure};
use std::fmt;

#[derive(Debug, Clone)]
pub(crate) struct PackageVersion(String);

impl PackageVersion {
    pub(super) fn new(version: String) -> Result<Self> {
        let valid = version.starts_with(|c: char| c.is_ascii_digit())
            && version
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || ".+~-:".contains(c));
        ensure!(valid, "invalid package version {version:?}");
        Ok(Self(version))
    }

    pub(crate) fn without_epoch(&self) -> &str {
        self.0
            .split_once(':')
            .map_or(self.0.as_str(), |(_, version)| version)
    }
}

impl fmt::Display for PackageVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
