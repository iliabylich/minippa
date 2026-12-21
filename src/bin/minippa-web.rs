use anyhow::Result;
use minippa::{config::Config, index::Index, signing_key::SigningKey, web};

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    let Config {
        port,
        token,
        dir,
        secret_path,
        github_owner,
    } = Config::from_env()?;

    let key = SigningKey::read(&secret_path)?;
    let index = Index::new(dir.clone(), key)?;
    web::serve(port, index, token, github_owner, dir).await
}
