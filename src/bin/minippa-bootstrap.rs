use anyhow::{Context as _, Result};
use minippa::{config::Config, gpg::GPG, system_deps::SystemDeps};

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    SystemDeps::ensure_installed().await?;
    let Config { dir, .. } = Config::from_env()?;

    GPG::generate_key().await?;
    let key = GPG::export_key().await?;

    tokio::fs::create_dir_all(&dir)
        .await
        .context("failed to create data dir")?;
    let dst = dir.join("public.gpg");
    tokio::fs::write(&dst, key)
        .await
        .with_context(|| format!("failed to write {dst:?}"))?;
    log::info!("Public key written to {dst:?}");

    Ok(())
}
