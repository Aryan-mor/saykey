//! Small filesystem helpers shared across modules.

use std::fs;
use std::path::Path;

/// Writes `bytes` to a sibling temp file, then renames it over `path`, so readers never see half a file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}
