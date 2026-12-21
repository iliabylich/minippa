use crate::{
    index::{Package, UploadError, index_files::IndexFiles, state::State},
    signing_key::SigningKey,
};
use anyhow::{Context as _, Result};
use async_tempfile::TempFile;
use camino::{Utf8Path, Utf8PathBuf};
use futures::{Stream, StreamExt as _};
use parking_lot::Mutex;
use std::{pin::pin, sync::Arc};
use tokio::io::AsyncWriteExt as _;

pub(crate) async fn receive<B, E>(
    dir: &Utf8Path,
    chunks: impl Stream<Item = Result<B, E>>,
) -> Result<TempFile, UploadError>
where
    B: AsRef<[u8]>,
    E: std::error::Error + Send + Sync + 'static,
{
    let mut tempfile = TempFile::new_in(dir.as_std_path())
        .await
        .context("failed to create upload tempfile")?;
    let mut chunks = pin!(chunks);
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk.context("failed to receive upload")?;
        tempfile
            .write_all(chunk.as_ref())
            .await
            .context("failed to write upload to tempfile")?;
    }
    tempfile
        .flush()
        .await
        .context("failed to flush upload tempfile")?;
    Ok(tempfile)
}

pub(crate) fn commit(
    dir: &Utf8Path,
    key: &SigningKey,
    state: &Mutex<State>,
    tempfile: TempFile,
) -> Result<(), UploadError> {
    let tempfile_path = Utf8PathBuf::try_from(tempfile.file_path().clone())
        .context("non-utf-8 upload tempfile path")?;
    let package = Package::read(&tempfile_path, None)?;
    log::info!(
        "Uploaded {} {} {} ({} bytes)",
        package.control.name,
        package.control.version,
        package.control.arch,
        package.size
    );

    let mut state = state.lock();

    let mut packages = state.packages.clone();
    let previous = packages.insert(package.clone());
    let files = IndexFiles::build(key, &packages)?;

    let dst_path = dir.join(&package.filename);
    log::info!("Moving upload to {dst_path:?}");
    std::fs::rename(&tempfile_path, &dst_path)
        .with_context(|| format!("failed to move upload to {dst_path:?}"))?;
    tempfile.keep();

    if let Some(previous) = previous
        && previous.filename != package.filename
    {
        let previous_path = dir.join(&previous.filename);
        log::info!(
            "Removing previous version of {}: {previous_path:?}",
            package.control.name
        );
        if let Err(err) = std::fs::remove_file(&previous_path) {
            let _ = std::fs::remove_file(&dst_path);
            return Err(anyhow::Error::new(err)
                .context(format!("failed to remove {previous_path:?}"))
                .into());
        }
    }

    state.packages = packages;
    state.files = Arc::new(files);

    Ok(())
}
