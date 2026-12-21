mod control;
mod control_tar;
mod decompress;
mod dpkg;

pub(crate) use control::{Control, ControlError};
use control_tar::ControlTarError;
use decompress::{DecompressError, decompress};
use dpkg::DpkgError;
use std::fs::File;

#[derive(Debug, thiserror::Error)]
pub(crate) enum DebError {
    #[error("invalid ar archive: {0}")]
    Dpkg(#[from] DpkgError),
    #[error("failed to decompress control.tar: {0}")]
    Decompress(#[from] DecompressError),
    #[error("invalid control.tar: {0}")]
    ControlTar(#[from] ControlTarError),
    #[error("invalid control file: {0}")]
    Control(#[from] ControlError),
}

pub(crate) fn get_package_info(deb: &mut File) -> Result<Control, DebError> {
    let (compression, control_tar) = dpkg::parse(deb)?;
    let control_tar = decompress(&compression, control_tar)?;
    let control = control_tar::parse(&control_tar)?;
    Ok(Control::new(control)?)
}
