//! SigmaOS-hostapd — backend-dispatch library.
//!
//! Plus a hostapd model: hostapd.conf parser with PHY/channel,
//! WPA/WPA2/WPA3 detection, RSN suites, PMF, validation.
#![forbid(unsafe_code)]
pub mod hostapd;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

/// Errors from backend dispatch.
#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    #[error("backend binary not found: {0}")]
    NotFound(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("backend exited with code {code}")]
    Failed { code: i32 },
}

/// Locate a backend binary: checks `SIGMAOS_HOSTAPD_BIN` env var first,
/// then PATH and common sbin directories.
///
/// When `SIGMAOS_HOSTAPD_BIN` is set the value is returned only if the path
/// actually exists on the filesystem — a non-existent path causes `None` so
/// that callers can map the absence to `BackendError::NotFound`.
pub fn find_backend(name: &str) -> Option<String> {
    // Check env-var override first.
    if let Ok(val) = std::env::var("SIGMAOS_HOSTAPD_BIN") {
        if !val.is_empty() {
            return if PathBuf::from(&val).exists() {
                Some(val)
            } else {
                None
            };
        }
    }

    let mut cands = vec![name.to_string()];
    for d in [
        "/usr/sbin",
        "/sbin",
        "/usr/bin",
        "/usr/local/sbin",
        "/usr/local/bin",
    ] {
        cands.push(format!("{d}/{name}"));
    }
    cands.into_iter().find(|c| PathBuf::from(c).exists())
}

/// Run a backend binary with the given arguments.
///
/// Returns `Ok(())` on success, `BackendError::NotFound` when the binary
/// cannot be located, `BackendError::Failed { code }` when it exits non-zero,
/// and `BackendError::Io` on I/O errors.
pub fn run_backend(name: &str, args: &[OsString]) -> Result<(), BackendError> {
    let bin = find_backend(name).ok_or_else(|| BackendError::NotFound(name.to_string()))?;
    let status = Command::new(&bin).args(args).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(BackendError::Failed {
            code: status.code().unwrap_or(-1),
        })
    }
}
