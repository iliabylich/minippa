use crate::config::{EMAIL, NAME};
use anyhow::{Context as _, Result};
use async_tempfile::TempFile;
use camino::{Utf8Path, Utf8PathBuf};
use tokio::io::AsyncWriteExt as _;

pub(crate) struct GpgConfig {
    _file: TempFile,
    path: Utf8PathBuf,
}

impl GpgConfig {
    pub(crate) async fn new() -> Result<Self> {
        let mut f = TempFile::new()
            .await
            .context("failed to create config tempfile")?;

        let contents = format!(
            r#"%no-protection
Key-Type: RSA
Key-Length: 4096
Key-Usage: cert,sign
Subkey-Type: RSA
Subkey-Length: 4096
Subkey-Usage: encrypt
Name-Real: {NAME}
Name-Email: {EMAIL}
Expire-Date: 0
%commit
"#
        );

        f.write_all(contents.as_bytes())
            .await
            .context("failed to write GPG config to tempfile")?;

        let path = Utf8PathBuf::try_from(f.file_path().clone())
            .context("non-utf-8 GPG config tempfile path")?;
        Ok(Self { _file: f, path })
    }

    pub(crate) fn path(&self) -> &Utf8Path {
        &self.path
    }
}
