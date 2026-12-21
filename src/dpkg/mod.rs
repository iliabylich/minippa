use anyhow::{Context as _, Result, bail};
use deb822_fast::Paragraph;
use std::{io::Read, path::Path};

#[derive(Debug)]
pub(crate) struct PackageInfo {
    pub(crate) name: String,
    pub(crate) version: String,
}

pub(crate) fn get_package_info(deb: impl Read) -> Result<PackageInfo> {
    let mut archive = ar::Archive::new(deb);

    while let Some(entry) = archive.next_entry() {
        let entry = entry.context("failed to read ar entry")?;
        let identifier = String::from_utf8(entry.header().identifier().to_vec())
            .context("non-utf-8 ar entry name")?;
        let Some(compression) = identifier.strip_prefix("control.tar") else {
            continue;
        };

        let control_tar: Box<dyn Read + '_> = match compression {
            "" => Box::new(entry),
            ".gz" => Box::new(flate2::read::GzDecoder::new(entry)),
            ".xz" => Box::new(lzma_rust2::XzReader::new(entry, false)),
            ".zst" => Box::new(
                ruzstd::decoding::StreamingDecoder::new(entry)
                    .context("failed to init zstd decoder")?,
            ),
            other => bail!("unsupported compression of {identifier:?}: {other:?}"),
        };
        return read_control(control_tar);
    }

    bail!("no control.tar in package")
}

fn read_control(control_tar: impl Read) -> Result<PackageInfo> {
    let mut tar = tar::Archive::new(control_tar);

    for entry in tar.entries().context("failed to read control.tar")? {
        let mut entry = entry.context("failed to read control.tar entry")?;
        let path = entry.path().context("invalid path in control.tar")?;
        if path.strip_prefix(".").unwrap_or(&path) != Path::new("control") {
            continue;
        }

        let mut control = String::new();
        entry
            .read_to_string(&mut control)
            .context("failed to read control file")?;
        let paragraph: Paragraph = control
            .parse()
            .map_err(|err| anyhow::anyhow!("failed to parse control file: {err:?}"))?;

        let field = |name: &str| {
            paragraph
                .get(name)
                .map(str::to_string)
                .with_context(|| format!("no {name} field in control file"))
        };
        return Ok(PackageInfo {
            name: field("Package")?,
            version: field("Version")?,
        });
    }

    bail!("no control file in control.tar")
}
