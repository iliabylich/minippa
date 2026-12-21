use anyhow::{Context as _, Result};
use async_tempfile::TempFile;
use axum::body::BodyDataStream;
use camino::Utf8Path;
use futures::StreamExt as _;
use tokio::io::AsyncWriteExt as _;

pub(crate) async fn receive(dir: &Utf8Path, mut chunks: BodyDataStream) -> Result<TempFile> {
    let mut tempfile = TempFile::new_in(dir.as_std_path())
        .await
        .context("failed to create upload tempfile")?;
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk.context("failed to receive upload")?;
        tempfile
            .write_all(&chunk)
            .await
            .context("failed to write upload to tempfile")?;
    }
    tempfile
        .flush()
        .await
        .context("failed to flush upload tempfile")?;
    Ok(tempfile)
}
