use std::io::{self, Read};

#[derive(Debug, thiserror::Error)]
pub(crate) enum DecompressError {
    #[error("unsupported compression {0:?}")]
    Unsupported(String),
    #[error("{0}")]
    Read(io::Error),
}

pub(crate) fn decompress(compression: &str, data: Vec<u8>) -> Result<Vec<u8>, DecompressError> {
    if compression.is_empty() {
        return Ok(data);
    }

    let data = data.as_slice();
    let mut decoder: Box<dyn Read> = match compression {
        ".gz" => Box::new(flate2::read::GzDecoder::new(data)),
        ".xz" => Box::new(lzma_rust2::XzReader::new(data, false)),
        ".zst" => Box::new(
            ruzstd::decoding::StreamingDecoder::new(data)
                .map_err(|err| DecompressError::Read(io::Error::other(err)))?,
        ),
        other => return Err(DecompressError::Unsupported(other.to_string())),
    };

    let mut decompressed = Vec::new();
    decoder
        .read_to_end(&mut decompressed)
        .map_err(DecompressError::Read)?;
    Ok(decompressed)
}
