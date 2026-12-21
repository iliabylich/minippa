use crate::{bash::bash, config::EMAIL, index::Packages};
use anyhow::{Context as _, Result};
use camino::Utf8Path;
use chrono::Utc;
use sha2::{Digest as _, Sha256};

pub(crate) async fn reindex(dir: &Utf8Path, packages: &Packages) -> Result<()> {
    log::info!("Reindexing...");

    let mut packages = packages.values().collect::<Vec<_>>();
    packages.sort_unstable_by(|a, b| a.name.cmp(&b.name));
    let packages_file = packages
        .iter()
        .map(|package| package.packages_entry())
        .collect::<Vec<_>>()
        .join("\n");

    let release_file = format!(
        "Date: {}\nSHA256:\n {} {} Packages\n",
        Utc::now().to_rfc2822(),
        hex::encode(Sha256::digest(&packages_file)),
        packages_file.len()
    );

    write(dir, "Packages", packages_file).await?;
    write(dir, "Release", release_file).await?;

    bash!(
        r#"cd "{dir}"
gpg --default-key "{EMAIL}" -abs -o - Release > Release.gpg
gpg --default-key "{EMAIL}" --clearsign -o - Release > InRelease
    "#
    )
    .await?;

    log::info!("Re-indexing has finished!");
    Ok(())
}

async fn write(dir: &Utf8Path, filename: &str, contents: String) -> Result<()> {
    let path = dir.join(filename);
    tokio::fs::write(&path, contents)
        .await
        .with_context(|| format!("failed to write {path:?}"))
}
