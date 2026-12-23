//! Decompress a verified `.gz` into its final place, checking the raw hash on the way.

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;

use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};

use super::verify::hex;
use crate::catalog::manifest::Blob;

#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error("unpacked file is corrupted (hash mismatch)")]
    HashMismatch,
    #[error("disk: {0}")]
    Io(#[from] io::Error),
}

/// Gunzips `gz` into `target` (atomically, through a temp file), verifies against `raw` when known,
/// deletes `gz`, and returns the raw size and hash.
pub fn install(gz: &Path, target: &Path, raw: Option<&Blob>) -> Result<(u64, String), InstallError> {
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = target.with_extension("unpacking");
    let mut decoder = GzDecoder::new(BufReader::new(File::open(gz)?));
    let mut out = BufWriter::new(File::create(&tmp)?);
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    let mut total = 0u64;
    loop {
        let n = decoder.read(&mut buf)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    out.flush()?;
    drop(out);
    let sha = hex(hasher);
    if raw.is_some_and(|r| r.bytes != total || r.sha256 != sha) {
        let _ = fs::remove_file(&tmp);
        return Err(InstallError::HashMismatch);
    }
    fs::rename(&tmp, target)?;
    let _ = fs::remove_file(gz);
    Ok((total, sha))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::GzEncoder;

    #[test]
    fn unpacks_and_checks() {
        let dir = tempfile::tempdir().unwrap();
        let gz = dir.path().join("a.gz");
        let mut enc = GzEncoder::new(File::create(&gz).unwrap(), Compression::default());
        enc.write_all(b"abc").unwrap();
        enc.finish().unwrap();
        let good = Blob {
            bytes: 3,
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
        };
        let target = dir.path().join("rev/a");
        assert_eq!(install(&gz, &target, Some(&good)).unwrap().0, 3);
        assert_eq!(fs::read(&target).unwrap(), b"abc");
        assert!(!gz.exists());
    }
}
