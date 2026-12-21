use anyhow::{Context as _, Result};
use sha2::{Digest as _, Sha256};
use std::{fs::File, io::Read as _};

pub(crate) fn sha256(file: &mut File) -> Result<String> {
    let mut hasher = Sha256::new();
    let mut buf = vec![0; 64 * 1024];
    loop {
        let n = file.read(&mut buf).context("failed to read file to hash")?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}
