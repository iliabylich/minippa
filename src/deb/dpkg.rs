use std::{
    fs::File,
    io::{self, Read as _, Seek as _, SeekFrom},
};

#[derive(Debug, thiserror::Error)]
pub(crate) enum DpkgError {
    #[error("{0}")]
    Read(io::Error),
    #[error("non-utf-8 entry name")]
    NonUtf8EntryName,
    #[error("no control.tar entry")]
    NoControlTar,
    #[error("no data.tar entry")]
    NoDataTar,
    #[error("truncated: archive needs {expected} bytes, file has {actual}")]
    Truncated { expected: u64, actual: u64 },
}

pub(crate) fn parse(deb: &mut File) -> Result<(String, Vec<u8>), DpkgError> {
    let mut control_tar = None;
    let mut has_data_tar = false;

    let mut archive = ar::Archive::new(&mut *deb);
    while let Some(entry) = archive.next_entry() {
        let mut entry = entry.map_err(DpkgError::Read)?;
        let identifier = String::from_utf8(entry.header().identifier().to_vec())
            .map_err(|_| DpkgError::NonUtf8EntryName)?;

        if let Some(compression) = identifier.strip_prefix("control.tar") {
            let mut data = Vec::new();
            entry.read_to_end(&mut data).map_err(DpkgError::Read)?;
            control_tar = Some((compression.to_string(), data));
        }
        has_data_tar |= identifier.starts_with("data.tar");
        entry.seek(SeekFrom::End(0)).map_err(DpkgError::Read)?;
    }
    drop(archive);

    let expected = deb.stream_position().map_err(DpkgError::Read)?;
    let actual = deb.metadata().map_err(DpkgError::Read)?.len();
    if expected > actual {
        return Err(DpkgError::Truncated { expected, actual });
    }

    let control_tar = control_tar.ok_or(DpkgError::NoControlTar)?;
    if !has_data_tar {
        return Err(DpkgError::NoDataTar);
    }
    Ok(control_tar)
}
