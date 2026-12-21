use anyhow::{Context as _, Result, ensure};
use camino::Utf8PathBuf;
use std::str::FromStr;

pub struct Config {
    pub port: u16,
    pub token: String,
    pub dir: Utf8PathBuf,
    pub secret_path: Utf8PathBuf,
}

pub(crate) const EMAIL: &str = "owner@this-repo.org";
pub(crate) const NAME: &str = "Owner Name";

impl Config {
    pub fn from_env() -> Result<Self> {
        let config = Self {
            port: var("MINIPPA_PORT")?,
            token: var("MINIPPA_TOKEN")?,
            dir: var("MINIPPA_DIR")?,
            secret_path: var("MINIPPA_SECRET_PATH")?,
        };
        ensure!(
            !config.secret_path.starts_with(&config.dir),
            "MINIPPA_SECRET_PATH must not be inside MINIPPA_DIR"
        );
        log::info!("Running with config {:?}", config);
        Ok(config)
    }
}

fn var<T>(name: &str) -> Result<T>
where
    T: FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    std::env::var(name)
        .with_context(|| format!("{name} is not set"))?
        .parse()
        .with_context(|| format!("{name} has invalid value"))
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("port", &self.port)
            .field("token", &"*****")
            .field("dir", &self.dir)
            .field("secret_path", &self.secret_path)
            .finish()
    }
}
