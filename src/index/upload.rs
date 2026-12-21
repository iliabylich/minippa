use crate::{
    bash::bash,
    config::EMAIL,
    index::{Package, Packages},
};
use anyhow::{Context as _, Result};
use async_tempfile::TempFile;
use camino::{Utf8Path, Utf8PathBuf};
use futures::{Stream, StreamExt as _};
use std::pin::pin;
use tokio::{io::AsyncWriteExt as _, sync::Mutex};

pub(crate) async fn upload<B, E>(
    dir: &Utf8Path,
    packages: &Mutex<Packages>,
    chunks: impl Stream<Item = Result<B, E>>,
) -> Result<()>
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

    let path = Utf8PathBuf::try_from(tempfile.file_path().clone())
        .context("non-utf-8 upload tempfile path")?;
    let mut package = tokio::task::spawn_blocking(move || Package::read(&path))
        .await
        .context("upload inspection task failed")??;
    log::info!(
        "Uploaded {} {} {} ({} bytes)",
        package.name,
        package.version,
        package.architecture,
        package.size
    );
    package.filename = package.canonical_filename();

    let mut packages = packages.lock().await;

    let dst = dir.join(&package.filename);
    log::info!("Moving upload to {dst:?}");
    tempfile.persist(&dst).await.map_err(|err| {
        let _ = std::fs::remove_file(&err.path);
        err.error
    })?;

    if let Some(previous) = packages.insert(package.name.clone(), package.clone())
        && previous.filename != package.filename
    {
        let path = dir.join(&previous.filename);
        log::info!("Removing previous version of {}: {path:?}", package.name);
        tokio::fs::remove_file(&path)
            .await
            .with_context(|| format!("failed to remove {path:?}"))?;
    }

    reindex(dir, &packages).await
}

async fn reindex(dir: &Utf8Path, packages: &Packages) -> Result<()> {
    log::info!("Reindexing...");

    let mut packages = packages.values().collect::<Vec<_>>();
    packages.sort_unstable_by(|a, b| a.name.cmp(&b.name));
    let entries = packages
        .iter()
        .map(|package| package.packages_entry())
        .collect::<Vec<_>>();
    let path = dir.join("Packages");
    tokio::fs::write(&path, entries.join("\n"))
        .await
        .with_context(|| format!("failed to write {path:?}"))?;

    bash!(
        r#"cd "{dir}"
rm -f Packages.gz Release Release.gpg InRelease
apt-ftparchive release . > Release
gpg --default-key "{EMAIL}" -abs -o - Release > Release.gpg
gpg --default-key "{EMAIL}" --clearsign -o - Release > InRelease
    "#
    )
    .await?;

    log::info!("Re-indexing has finished!");
    Ok(())
}
