use std::fmt;

#[derive(Debug, Clone)]
pub(crate) struct PackageControl(pub(super) String);

impl fmt::Display for PackageControl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
