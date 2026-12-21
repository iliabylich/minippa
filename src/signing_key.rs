use crate::config::{EMAIL, NAME};
use anyhow::{Context as _, Result, bail};
use camino::Utf8Path;
use pgp::{
    composed::{
        ArmorOptions, CleartextSignedMessage, Deserializable as _, DetachedSignature, KeyType,
        SecretKeyParamsBuilder, SignedSecretKey,
    },
    crypto::hash::HashAlgorithm,
    types::Password,
};
use std::{
    fs::OpenOptions,
    io::{ErrorKind, Write as _},
    os::unix::fs::OpenOptionsExt as _,
};

pub struct SigningKey {
    pub secret: SignedSecretKey,
    pub public: String,
}

impl SigningKey {
    fn new(secret: SignedSecretKey) -> Result<Self> {
        let public = secret
            .to_public_key()
            .to_armored_string(ArmorOptions::default())
            .context("failed to armor public key")?;
        Ok(Self { secret, public })
    }

    pub fn generate() -> Result<Self> {
        let params = SecretKeyParamsBuilder::default()
            .key_type(KeyType::Ed25519Legacy)
            .can_certify(true)
            .can_sign(true)
            .primary_user_id(format!("{NAME} <{EMAIL}>"))
            .build()
            .context("failed to build key params")?;
        let secret = params
            .generate(&mut rand::rng())
            .context("failed to generate key")?;
        Self::new(secret)
    }

    pub fn read(secret_path: &Utf8Path) -> Result<Self> {
        let (secret, _) = SignedSecretKey::from_armor_file(secret_path)
            .with_context(|| format!("failed to read secret key from {secret_path:?}"))?;
        let this = Self::new(secret)?;
        this.sign_detached(b"")
            .with_context(|| format!("secret key {secret_path:?} can't be used for signing"))?;
        Ok(this)
    }

    pub fn write(&self, secret_path: &Utf8Path) -> Result<()> {
        let armored = self
            .secret
            .to_armored_string(ArmorOptions::default())
            .context("failed to armor secret key")?;
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(secret_path)
        {
            Err(err) if err.kind() == ErrorKind::AlreadyExists => {
                bail!(
                    "secret key {secret_path:?} already exists. Either use it as is or remove it manually."
                )
            }
            file => file.with_context(|| format!("failed to create {secret_path:?}"))?,
        };
        file.write_all(armored.as_bytes())
            .with_context(|| format!("failed to write {secret_path:?}"))
    }

    pub(crate) fn sign_inline(&self, text: &str) -> Result<String> {
        CleartextSignedMessage::sign(
            &mut rand::rng(),
            text,
            &self.secret.primary_key,
            &Password::empty(),
        )
        .context("failed to sign")?
        .to_armored_string(ArmorOptions::default())
        .context("failed to armor signed message")
    }

    pub(crate) fn sign_detached(&self, data: &[u8]) -> Result<String> {
        DetachedSignature::sign_binary_data(
            &mut rand::rng(),
            &self.secret.primary_key,
            &Password::empty(),
            HashAlgorithm::Sha256,
            data,
        )
        .context("failed to sign")?
        .to_armored_string(ArmorOptions::default())
        .context("failed to armor signature")
    }
}
