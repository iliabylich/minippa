use crate::bash::bash;
use anyhow::Result;
use futures::try_join;

pub struct SystemDeps;

impl SystemDeps {
    pub async fn ensure_installed() -> Result<()> {
        try_join!(bash!("apt-ftparchive --version"), bash!("gpg --version"),)?;

        Ok(())
    }
}
