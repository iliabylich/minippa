use anyhow::Result;
use minippa::{config::Config, index::Index, system_deps::SystemDeps, web};

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    SystemDeps::ensure_installed().await?;
    let Config { port, token, dir } = Config::from_env()?;

    let index = Index::new(&dir).await?;
    web::serve(port, index, &token, &dir).await
}
