use anyhow::Result;
use minippa::{config::Config, signing_key::SigningKey};

fn main() -> Result<()> {
    env_logger::init();
    let Config { secret_path, .. } = Config::from_env()?;

    let key = SigningKey::generate()?;
    key.write(&secret_path)?;
    log::info!("Secret key written to {secret_path:?}");

    Ok(())
}
