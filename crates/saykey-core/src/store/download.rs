//! Resumable HTTP download with hashing as the bytes arrive.

use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use reqwest::StatusCode;
use reqwest::blocking::Client;
use reqwest::header::RANGE;
use sha2::{Digest, Sha256};

use super::verify::{hash_into, hex};
use crate::catalog::manifest::Blob;
use crate::settings::limits;

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error("cancelled")]
    Cancelled,
    #[error("download corrupted (hash mismatch)")]
    HashMismatch,
    #[error("network: {0}")]
    Network(String),
    #[error("disk: {0}")]
    Io(#[from] std::io::Error),
}

pub fn client() -> Result<Client, DownloadError> {
    Client::builder()
        .connect_timeout(Duration::from_secs(limits::DOWNLOAD_CONNECT_TIMEOUT_SECS))
        .timeout(None)
        .user_agent(concat!("saykey/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| DownloadError::Network(e.to_string()))
}

/// One attempt: resumes `part` if it exists, appends the rest, then checks size and hash.
fn attempt(
    client: &Client,
    url: &str,
    part: &Path,
    expected: &Blob,
    on_progress: &mut dyn FnMut(u64),
    cancel: &AtomicBool,
) -> Result<(), DownloadError> {
    let mut hasher = Sha256::new();
    let mut have = if part.exists() {
        hash_into(part, &mut hasher)?
    } else {
        0
    };
    if have > expected.bytes {
        fs::remove_file(part)?;
        hasher = Sha256::new();
        have = 0;
    }
    if have < expected.bytes {
        let mut req = client.get(url);
        if have > 0 {
            req = req.header(RANGE, format!("bytes={have}-"));
        }
        let mut resp = req
            .send()
            .and_then(reqwest::blocking::Response::error_for_status)
            .map_err(|e| net(&e))?;
        if have > 0 && resp.status() != StatusCode::PARTIAL_CONTENT {
            hasher = Sha256::new();
            have = 0;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .append(have > 0)
            .truncate(have == 0)
            .open(part)?;
        let mut buf = vec![0u8; 1 << 16];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(DownloadError::Cancelled);
            }
            let n = resp
                .read(&mut buf)
                .map_err(|e| DownloadError::Network(e.to_string()))?;
            if n == 0 {
                break;
            }
            file.write_all(&buf[..n])?;
            hasher.update(&buf[..n]);
            have += n as u64;
            on_progress(have);
        }
        file.flush()?;
    }
    if have != expected.bytes || hex(hasher) != expected.sha256 {
        return Err(DownloadError::HashMismatch);
    }
    Ok(())
}

fn net(e: &reqwest::Error) -> DownloadError {
    DownloadError::Network(e.to_string())
}

/// Sleeps `ms` in small steps so a cancel is noticed quickly.
fn backoff(ms: u64, cancel: &AtomicBool) -> Result<(), DownloadError> {
    let steps = ms / 100;
    for _ in 0..steps {
        if cancel.load(Ordering::Relaxed) {
            return Err(DownloadError::Cancelled);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

/// Downloads `url` to `part` with resume, retries with exponential backoff, and one fresh retry after a
/// hash mismatch.
pub fn download(
    client: &Client,
    url: &str,
    part: &Path,
    expected: &Blob,
    on_progress: &mut dyn FnMut(u64),
    cancel: &AtomicBool,
) -> Result<(), DownloadError> {
    let mut mismatch_retried = false;
    let mut attempt_no = 0;
    loop {
        match attempt(client, url, part, expected, on_progress, cancel) {
            Ok(()) => return Ok(()),
            Err(DownloadError::Cancelled) => return Err(DownloadError::Cancelled),
            Err(DownloadError::HashMismatch) if !mismatch_retried => {
                log::warn!("hash mismatch for {url}; retrying from scratch");
                let _ = fs::remove_file(part);
                mismatch_retried = true;
            }
            Err(DownloadError::HashMismatch) => {
                let _ = fs::remove_file(part);
                return Err(DownloadError::HashMismatch);
            }
            Err(e) if attempt_no < limits::DOWNLOAD_MAX_RETRIES => {
                log::warn!("download of {url} failed ({e}); retry {}", attempt_no + 1);
                backoff(limits::DOWNLOAD_BACKOFF_BASE_MS << attempt_no, cancel)?;
                attempt_no += 1;
            }
            Err(e) => return Err(e),
        }
    }
}
