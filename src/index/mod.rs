mod find;
mod list;
mod make_install_script;
mod package;
mod upload;

use anyhow::{Context as _, Result};
pub(crate) use make_install_script::make_install_script;
pub(crate) use package::Package;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct Index {
    dir: Arc<Mutex<String>>,
}

impl Index {
    pub async fn new(dir: &str) -> Result<Self> {
        tokio::fs::create_dir_all(dir)
            .await
            .context("failed to create data dir")?;
        Ok(Self {
            dir: Arc::new(Mutex::new(dir.to_string())),
        })
    }

    pub(crate) async fn upload(&self, filename: String, data: Vec<u8>) -> Result<()> {
        let dir = self.dir.lock().await;
        upload::upload(&dir, filename, data).await
    }

    pub(crate) async fn list(&self) -> Result<Vec<Package>> {
        let dir = self.dir.lock().await;
        list::list(&dir, None).await
    }

    pub(crate) async fn find(&self, name: String) -> Result<Option<Package>> {
        let dir = self.dir.lock().await;
        find::find(&dir, name).await
    }
}
