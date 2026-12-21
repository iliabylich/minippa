use crate::{
    bash::bash,
    config::EMAIL,
    dpkg::get_package_info,
    index::{Package, State},
};
use anyhow::{Context as _, Result};
use camino::Utf8Path;
use std::time::SystemTime;

pub(crate) async fn upload(state: &mut State, data: Vec<u8>) -> Result<()> {
    let (name, version, architecture, control) = get_package_info(data.as_slice())?;
    log::info!("Uploaded {name} {version} {architecture}");

    let filename = format!("{name}_{}_{architecture}.deb", version.without_epoch());
    let dst = state.dir.join(&filename);
    log::info!("Writing {dst:?}");
    tokio::fs::write(&dst, data)
        .await
        .with_context(|| format!("failed to write {dst:?}"))?;

    let package = Package::new(name, version, control, filename, SystemTime::now());
    if let Some(previous) = state.packages.insert(package.name.clone(), package.clone())
        && previous.filename != package.filename
    {
        let path = state.dir.join(&previous.filename);
        log::info!("Removing previous version of {}: {path:?}", package.name);
        tokio::fs::remove_file(&path)
            .await
            .with_context(|| format!("failed to remove {path:?}"))?;
    }

    reindex(&state.dir).await
}

async fn reindex(dir: &Utf8Path) -> Result<()> {
    log::info!("Reindexing...");

    bash!(
        r#"cd "{dir}"
rm -f Packages Packages.gz Release Release.gpg InRelease
dpkg-scanpackages --multiversion . > Packages 2> /dev/null
gzip -k -f Packages
apt-ftparchive release . > Release
gpg --default-key "{EMAIL}" -abs -o - Release > Release.gpg
gpg --default-key "{EMAIL}" --clearsign -o - Release > InRelease
    "#
    )
    .await?;

    log::info!("Re-indexing has finished!");
    Ok(())
}
