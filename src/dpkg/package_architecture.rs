use anyhow::{Result, ensure};
use std::fmt;

#[derive(Debug, Clone)]
pub(crate) struct PackageArchitecture(String);

impl PackageArchitecture {
    pub(super) fn new(architecture: String) -> Result<Self> {
        let valid = !architecture.is_empty()
            && architecture
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        ensure!(valid, "invalid package architecture {architecture:?}");
        Ok(Self(architecture))
    }
}

impl fmt::Display for PackageArchitecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
