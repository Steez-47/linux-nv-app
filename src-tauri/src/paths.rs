//! Well-known filesystem locations. All modules MUST use these instead of
//! hard-coding paths so tests can redirect them via `NV_CONTROL_HOME`.

use std::path::PathBuf;

fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"))
}

/// Root override for tests: if `NV_CONTROL_HOME` is set, config/data/cache live under it.
fn override_root() -> Option<PathBuf> {
    std::env::var_os("NV_CONTROL_HOME").map(PathBuf::from)
}

/// ~/.config/nv-control — settings.json, profiles/*.toml
pub fn config_dir() -> PathBuf {
    override_root()
        .map(|r| r.join("config"))
        .unwrap_or_else(|| dirs::config_dir().unwrap_or_else(|| home().join(".config")).join("nv-control"))
}

/// ~/.local/share/nv-control — dlss/ library cache, backups index, gpu state
pub fn data_dir() -> PathBuf {
    override_root()
        .map(|r| r.join("data"))
        .unwrap_or_else(|| dirs::data_dir().unwrap_or_else(|| home().join(".local/share")).join("nv-control"))
}

/// ~/.cache/nv-control — release listings, cover art
pub fn cache_dir() -> PathBuf {
    override_root()
        .map(|r| r.join("cache"))
        .unwrap_or_else(|| dirs::cache_dir().unwrap_or_else(|| home().join(".cache")).join("nv-control"))
}

/// Per-game & global launch profiles (games module).
pub fn profiles_dir() -> PathBuf {
    config_dir().join("profiles")
}

/// Downloaded DLSS libraries: <data>/dlss/<kind>/<platform>/<version>/<file>
pub fn dlss_library_dir() -> PathBuf {
    data_dir().join("dlss")
}

pub fn settings_file() -> PathBuf {
    config_dir().join("settings.json")
}

pub fn ensure_dirs() -> std::io::Result<()> {
    for d in [config_dir(), data_dir(), cache_dir(), profiles_dir(), dlss_library_dir()] {
        std::fs::create_dir_all(d)?;
    }
    Ok(())
}
