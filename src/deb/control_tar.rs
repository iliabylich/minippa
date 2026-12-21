use camino::Utf8Path;
use std::io::{self, Read as _};

#[derive(Debug, thiserror::Error)]
pub(crate) enum ControlTarError {
    #[error("{0}")]
    Read(io::Error),
    #[error("non-utf-8 entry path")]
    NonUtf8Path,
    #[error("no control file")]
    NoControl,
    #[error("failed to read control file: {0}")]
    ReadControl(io::Error),
}

pub(crate) fn parse(control_tar: &[u8]) -> Result<String, ControlTarError> {
    let mut tar = tar::Archive::new(control_tar);

    for entry in tar.entries().map_err(ControlTarError::Read)? {
        let mut entry = entry.map_err(ControlTarError::Read)?;
        let entry_path = entry.path().map_err(ControlTarError::Read)?;
        let entry_path = Utf8Path::from_path(&entry_path).ok_or(ControlTarError::NonUtf8Path)?;
        if entry_path.strip_prefix(".").unwrap_or(entry_path) != "control" {
            continue;
        }

        let mut control = String::new();
        entry
            .read_to_string(&mut control)
            .map_err(ControlTarError::ReadControl)?;
        return Ok(control);
    }

    Err(ControlTarError::NoControl)
}
