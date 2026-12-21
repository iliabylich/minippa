use anyhow::{Result, ensure};
use deb822_fast::Paragraph;
use std::fmt;

#[derive(Debug, Clone)]
pub(crate) struct PackageControl(String);

impl PackageControl {
    pub(super) fn new(text: String, paragraph: &Paragraph) -> Result<Self> {
        for field in ["Filename", "Size", "MD5sum", "SHA1", "SHA256", "SHA512"] {
            ensure!(
                paragraph.get(field).is_none(),
                "control file must not contain {field} field"
            );
        }
        Ok(Self(text))
    }
}

impl fmt::Display for PackageControl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
