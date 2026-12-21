use anyhow::{Context as _, Result};
use minippa::{config::Config, signing_key::SigningKey};

fn main() -> Result<()> {
    env_logger::init();
    let Config {
        dir, secret_path, ..
    } = Config::from_env()?;

    let key = SigningKey::generate()?;
    key.write(&secret_path)?;
    log::info!("Secret key written to {secret_path:?}");

    std::fs::create_dir_all(&dir).context("failed to create data dir")?;
    let public_key_path = dir.join("public.gpg");
    std::fs::write(&public_key_path, key.public_key()?)
        .with_context(|| format!("failed to write {public_key_path:?}"))?;
    log::info!("Public key written to {public_key_path:?}");

    Ok(())
}
