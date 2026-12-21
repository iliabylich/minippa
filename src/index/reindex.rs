use crate::{index::Packages, signing_key::SigningKey};
use anyhow::{Context as _, Result};
use camino::Utf8Path;
use chrono::Utc;
use sha2::{Digest as _, Sha256};

pub(crate) async fn reindex(dir: &Utf8Path, key: &SigningKey, packages: &Packages) -> Result<()> {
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

    let release_gpg = key.sign_detached(release_file.as_bytes())?;
    let in_release = key.sign_inline(&release_file)?;

    write(dir, "Packages", packages_file).await?;
    write(dir, "Release", release_file).await?;
    write(dir, "Release.gpg", release_gpg).await?;
    write(dir, "InRelease", in_release).await?;

    log::info!("Re-indexing has finished!");
    Ok(())
}

async fn write(dir: &Utf8Path, filename: &str, contents: String) -> Result<()> {
    let file_path = dir.join(filename);
    tokio::fs::write(&file_path, contents)
        .await
        .with_context(|| format!("failed to write {file_path:?}"))
}
