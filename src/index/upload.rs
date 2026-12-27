use crate::{
    index::{Package, UploadError, index_files::IndexFiles, packages::Packages},
    signing_key::SigningKey,
};
use anyhow::{Context as _, Result};
use async_tempfile::TempFile;
use camino::Utf8Path;

pub(crate) fn commit(
    dir: &Utf8Path,
    key: &SigningKey,
    packages: &mut Packages,
    files: &mut IndexFiles,
    tempfile: TempFile,
) -> Result<(), UploadError> {
    let tempfile_path = Utf8Path::from_path(tempfile.file_path()).unwrap_or_else(|| unreachable!());
    let package = Package::read(tempfile_path)?;
    log::info!(
        "Uploaded {} {} {}",
        package.name,
        package.version,
        package.arch
    );

    let dst_path = dir.join(&package.filename);
    log::info!("Moving upload to {dst_path:?}");
    std::fs::rename(tempfile_path, &dst_path)
        .with_context(|| format!("failed to move upload to {dst_path:?}"))?;
    let _ = tempfile.keep();

    let (package, previous) = packages.insert(package);
    if let Some(previous) = previous
        && previous.filename != package.filename
    {
        let previous_path = dir.join(&previous.filename);
        log::info!(
            "Removing previous version of {} for {} at {previous_path:?}",
            package.name,
            package.arch
        );
        if let Err(err) = std::fs::remove_file(&previous_path) {
            log::error!("failed to remove {previous_path:?}: {err:?}");
        }
    }

    *files = IndexFiles::build(key, packages)?;

    Ok(())
}
