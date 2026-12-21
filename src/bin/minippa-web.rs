use anyhow::Result;
use minippa::{config::Config, index, system_deps::SystemDeps, web};

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    SystemDeps::ensure_installed().await?;
    let Config { port, token, dir } = Config::read().await?;

    let (index, index_ctl) = index::spawn(&dir);
    let web = web::spawn(port, index_ctl, &token, &dir).await?;
    tokio::try_join!(index, web)?;

    Ok(())
}
