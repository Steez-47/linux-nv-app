//! `nvidia-settings` (NV-CONTROL X extension) access. Only works in X11
//! sessions; on Wayland every nvidia-settings-only control is unavailable.

use crate::error::{AppError, AppResult};
use std::process::Command;

pub const WAYLAND_REASON: &str = "Needs an X11 session: nvidia-settings can only change this through the X server, \
     which isn't available on Wayland. Log into a Plasma (X11) session to use it.";

/// "wayland" | "x11" | "unknown" (from XDG_SESSION_TYPE, falling back to display env vars).
pub fn session_type() -> String {
    match std::env::var("XDG_SESSION_TYPE").map(|s| s.to_ascii_lowercase()) {
        Ok(s) if s == "wayland" || s == "x11" => s,
        _ if std::env::var_os("WAYLAND_DISPLAY").is_some() => "wayland".into(),
        _ if std::env::var_os("DISPLAY").is_some() => "x11".into(),
        _ => "unknown".into(),
    }
}

pub fn is_x11() -> bool {
    session_type() == "x11"
}

pub fn binary() -> Option<std::path::PathBuf> {
    which("nvidia-settings")
}

pub fn which(name: &str) -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .chain(["/usr/bin".into(), "/usr/sbin".into(), "/usr/local/bin".into()])
        .map(|d| d.join(name))
        .find(|p| {
            use std::os::unix::fs::PermissionsExt;
            p.metadata().map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false)
        })
}

/// Why nvidia-settings controls can't be used right now, if they can't.
pub fn unavailable_reason() -> Option<String> {
    if !is_x11() {
        return Some(WAYLAND_REASON.into());
    }
    if binary().is_none() {
        return Some("nvidia-settings is not installed (dnf install nvidia-settings).".into());
    }
    None
}

/// Query an integer attribute, e.g. `DigitalVibrance` or `[gpu:0]/GpuPowerMizerMode`.
pub fn query_int(attr: &str) -> Option<i64> {
    let bin = binary()?;
    let out = Command::new(bin).args(["-t", "-q", attr]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout).lines().find_map(|l| l.trim().parse::<i64>().ok())
}

/// Assign an attribute value. No root needed.
pub fn assign(attr: &str, value: i64) -> AppResult<()> {
    if let Some(r) = unavailable_reason() {
        return Err(AppError::Unsupported(r));
    }
    let bin = binary().expect("checked above");
    let out = Command::new(bin).args(["-a", &format!("{attr}={value}")]).output()?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    // nvidia-settings exits 0 even on some failures; it prints "ERROR:" lines.
    if !out.status.success() || stderr.contains("ERROR") {
        let msg = stderr.lines().find(|l| l.contains("ERROR")).unwrap_or(stderr.trim()).trim().to_string();
        return Err(AppError::Other(format!("nvidia-settings could not set {attr}: {msg}")));
    }
    Ok(())
}
