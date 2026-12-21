use crate::bash::bash;
use anyhow::Result;

pub struct SystemDeps;

impl SystemDeps {
    pub async fn ensure_installed() -> Result<()> {
        bash!("gpg --version").await?;
        Ok(())
    }
}
