mod package_architecture;
mod package_control;
mod package_name;
mod package_version;

use anyhow::{Context as _, Result, anyhow, bail};
use camino::Utf8Path;
use deb822_fast::Paragraph;
pub(crate) use package_architecture::PackageArchitecture;
pub(crate) use package_control::PackageControl;
pub(crate) use package_name::PackageName;
pub(crate) use package_version::PackageVersion;
use std::{fs::File, io::Read};

pub(crate) fn get_package_info(
    deb: &mut File,
) -> Result<(
    PackageName,
    PackageVersion,
    PackageArchitecture,
    PackageControl,
)> {
    let control_tar = find_control_tar(deb)?;
    let control = find_control(&control_tar)?;

    let paragraph: Paragraph = control
        .parse()
        .map_err(|err| anyhow!("failed to parse control file: {err:?}"))?;
    let field = |name: &str| {
        paragraph
            .get(name)
            .map(str::to_string)
            .with_context(|| format!("no {name} field in control file"))
    };
    let name = PackageName::new(field("Package")?)?;
    let version = PackageVersion::new(field("Version")?)?;
    let architecture = PackageArchitecture::new(field("Architecture")?)?;

    Ok((
        name,
        version,
        architecture,
        PackageControl::new(control.trim().to_string(), &paragraph)?,
    ))
}

fn find_control_tar(deb: &mut File) -> Result<Vec<u8>> {
    let mut archive = ar::Archive::new(deb);

    while let Some(entry) = archive.next_entry() {
        let entry = entry.context("failed to read ar entry")?;
        let identifier = String::from_utf8(entry.header().identifier().to_vec())
            .context("non-utf-8 ar entry name")?;
        let Some(compression) = identifier.strip_prefix("control.tar") else {
            continue;
        };

        return decompress(entry, compression)
            .with_context(|| format!("failed to decompress {identifier:?}"));
    }

    bail!("no control.tar in package")
}

fn decompress(entry: impl Read, compression: &str) -> Result<Vec<u8>> {
    let mut decoder: Box<dyn Read> = match compression {
        "" => Box::new(entry),
        ".gz" => Box::new(flate2::read::GzDecoder::new(entry)),
        ".xz" => Box::new(lzma_rust2::XzReader::new(entry, false)),
        ".zst" => Box::new(
            ruzstd::decoding::StreamingDecoder::new(entry)
                .context("failed to init zstd decoder")?,
        ),
        other => bail!("unsupported compression {other:?}"),
    };

    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed)?;
    Ok(decompressed)
}

fn find_control(control_tar: &[u8]) -> Result<String> {
    let mut tar = tar::Archive::new(control_tar);

    for entry in tar.entries().context("failed to read control.tar")? {
        let mut entry = entry.context("failed to read control.tar entry")?;
        let entry_path = entry.path().context("invalid path in control.tar")?;
        let entry_path =
            Utf8Path::from_path(&entry_path).context("non-utf-8 path in control.tar")?;
        if entry_path.strip_prefix(".").unwrap_or(entry_path) != "control" {
            continue;
        }

        let mut control = String::new();
        entry
            .read_to_string(&mut control)
            .context("failed to read control file")?;
        return Ok(control);
    }

    bail!("no control file in control.tar")
}
