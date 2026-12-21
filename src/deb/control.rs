use deb822_fast::Paragraph;

#[derive(Debug, Clone)]
pub(crate) struct Control {
    pub(crate) name: String,
    pub(crate) version: String,
    pub(crate) arch: String,
    pub(crate) content: String,
}

impl Control {
    pub(crate) fn new(content: String) -> Result<Self, ControlError> {
        let paragraph: Paragraph = content.parse().map_err(ControlError::Parse)?;
        let field = |name: &'static str| {
            paragraph
                .get(name)
                .map(str::to_string)
                .ok_or(ControlError::MissingField(name))
        };

        let name = field("Package")?;
        let mut chars = name.chars();
        let valid_name = chars
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            && name.len() >= 2
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "+-.".contains(c));
        if !valid_name {
            return Err(ControlError::InvalidName(name));
        }

        let version = field("Version")?;
        let valid_version = version.starts_with(|c: char| c.is_ascii_digit())
            && version
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || ".+~-:".contains(c));
        if !valid_version {
            return Err(ControlError::InvalidVersion(version));
        }

        let arch = field("Architecture")?;
        let valid_arch = !arch.is_empty()
            && arch
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !valid_arch {
            return Err(ControlError::InvalidArchitecture(arch));
        }

        for field in ["Filename", "Size", "MD5sum", "SHA1", "SHA256", "SHA512"] {
            if paragraph.get(field).is_some() {
                return Err(ControlError::ForbiddenField(field));
            }
        }

        Ok(Self {
            name,
            version,
            arch,
            content: content.trim().to_string(),
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ControlError {
    #[error("{0}")]
    Parse(deb822_fast::Error),
    #[error("no {0} field")]
    MissingField(&'static str),
    #[error("invalid package name {0:?}")]
    InvalidName(String),
    #[error("invalid package version {0:?}")]
    InvalidVersion(String),
    #[error("invalid package architecture {0:?}")]
    InvalidArchitecture(String),
    #[error("must not contain {0} field")]
    ForbiddenField(&'static str),
}
