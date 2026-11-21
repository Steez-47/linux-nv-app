//! `system_info`: driver, kernel, distro, desktop, session, Proton builds, tools.

use crate::gpu::nvsettings::{session_type, which};
use crate::models::{SystemInfo, ToolStatus};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub fn collect() -> SystemInfo {
    let tools = std::thread::scope(|s| {
        let handles: Vec<_> = TOOLS.iter().map(|t| s.spawn(move || tool_status(t))).collect();
        handles.into_iter().map(|h| h.join().unwrap_or_else(|_| unreachable_tool())).collect()
    });
    SystemInfo {
        driver_version: crate::gpu::nvml::driver_version().or_else(proc_driver_version),
        kernel: std::fs::read_to_string("/proc/sys/kernel/osrelease").map(|s| s.trim().to_string()).unwrap_or_default(),
        distro: std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|s| os_release_field(&s, "PRETTY_NAME"))
            .unwrap_or_else(|| "Linux".into()),
        desktop: std::env::var("XDG_CURRENT_DESKTOP").ok().filter(|s| !s.is_empty()),
        session_type: session_type(),
        proton_versions: proton_versions(&steam_roots()),
        tools,
    }
}

fn unreachable_tool() -> ToolStatus {
    ToolStatus { name: "?".into(), installed: false, version: None, path: None }
}

fn proc_driver_version() -> Option<String> {
    // "NVRM version: NVIDIA UNIX Open Kernel Module for x86_64  615.78.08  Release Build ..."
    let s = std::fs::read_to_string("/proc/driver/nvidia/version").ok()?;
    let re = regex::Regex::new(r"\b(\d{3,}\.\d+(?:\.\d+)?)\b").ok()?;
    re.captures(s.lines().next()?).map(|c| c[1].to_string())
}

pub fn os_release_field(body: &str, key: &str) -> Option<String> {
    body.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == key).then(|| v.trim().trim_matches('"').trim_matches('\'').to_string())
    })
}

struct Tool {
    /// Display name (matches the SystemInfo doc: gamemode, mangohud, …).
    name: &'static str,
    /// Executable to look for.
    bin: &'static str,
    /// Args printing a version (None = don't run it).
    version_args: Option<&'static [&'static str]>,
    /// Non-executable fallbacks (e.g. Vulkan layer manifests).
    files: &'static [&'static str],
}

const TOOLS: &[Tool] = &[
    Tool { name: "gamemode", bin: "gamemoderun", version_args: None, files: &[] },
    Tool { name: "mangohud", bin: "mangohud", version_args: None, files: &[] },
    Tool { name: "gamescope", bin: "gamescope", version_args: Some(&["--version"]), files: &[] },
    Tool { name: "nvidia-settings", bin: "nvidia-settings", version_args: Some(&["--version"]), files: &[] },
    Tool { name: "nvidia-smi", bin: "nvidia-smi", version_args: Some(&["--version"]), files: &[] },
    Tool { name: "pkexec", bin: "pkexec", version_args: Some(&["--version"]), files: &[] },
    Tool {
        name: "vkbasalt",
        bin: "vkbasalt",
        version_args: None,
        files: &[
            "/usr/share/vulkan/implicit_layer.d/vkBasalt.json",
            "/usr/share/vulkan/implicit_layer.d/vkBasalt.x86_64.json",
            "/etc/vulkan/implicit_layer.d/vkBasalt.json",
            "~/.local/share/vulkan/implicit_layer.d/vkBasalt.json",
        ],
    },
];

fn expand(p: &str) -> PathBuf {
    match p.strip_prefix("~/") {
        Some(rest) => dirs::home_dir().unwrap_or_default().join(rest),
        None => PathBuf::from(p),
    }
}

fn tool_status(t: &Tool) -> ToolStatus {
    let path = which(t.bin).or_else(|| t.files.iter().map(|f| expand(f)).find(|p| p.is_file()));
    let version = match (&path, t.version_args) {
        (Some(p), Some(args)) => run_version(p, args).or_else(|| package_version(p)),
        // gamemode: ask the daemon binary, cheap and doesn't start a game.
        (Some(p), None) if t.name == "gamemode" => {
            which("gamemoded").and_then(|d| run_version(&d, &["--version"])).or_else(|| package_version(p))
        }
        (Some(p), None) if t.name == "mangohud" => package_version(p).or_else(|| mangohud_version(p)),
        (Some(p), None) if t.name == "vkbasalt" => vk_layer_version(p),
        _ => None,
    };
    ToolStatus {
        name: t.name.into(),
        installed: path.is_some(),
        version,
        path: path.map(|p| p.to_string_lossy().into_owned()),
    }
}

/// Pull a version out of tool output: an explicit "version X" wins, then any
/// dotted number.
pub fn extract_version(text: &str) -> Option<String> {
    let explicit = regex::Regex::new(r"(?i)\bversion\s*:?\s*v?(\d+(?:\.\d+)*(?:-[0-9A-Za-z.]+)?)").ok()?;
    if let Some(c) = explicit.captures(text) {
        return Some(c[1].to_string());
    }
    let dotted = regex::Regex::new(r"\bv?(\d+\.\d+(?:\.\d+)*)").ok()?;
    dotted.captures(text).map(|c| c[1].to_string())
}

/// Version from the package that owns `path` (rpm or dpkg). Cheap and exact.
fn package_version(path: &Path) -> Option<String> {
    let p = path.to_string_lossy();
    if which("rpm").is_some() {
        let out = Command::new("rpm").args(["-qf", "--qf", "%{VERSION}\n", &p]).stderr(Stdio::null()).output().ok()?;
        let v = String::from_utf8_lossy(&out.stdout).lines().next()?.trim().to_string();
        return (out.status.success() && !v.is_empty() && !v.contains(' ')).then_some(v);
    }
    if which("dpkg-query").is_some() {
        let out = Command::new("dpkg-query").args(["-S", &p]).stderr(Stdio::null()).output().ok()?;
        let pkg = String::from_utf8_lossy(&out.stdout).lines().next()?.split(':').next()?.trim().to_string();
        let out = Command::new("dpkg-query").args(["-W", "-f", "${Version}", &pkg]).stderr(Stdio::null()).output().ok()?;
        let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
        return (!v.is_empty()).then_some(v);
    }
    None
}

/// Run `bin args…` with a 1.5 s timeout and pull a version out of stdout/stderr.
fn run_version(bin: &Path, args: &[&str]) -> Option<String> {
    let mut child = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() < Duration::from_millis(1500) => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    let text = format!("{}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let ansi = regex::Regex::new(r"\x1b\[[0-9;]*m").ok()?;
    let text = ansi.replace_all(&text, "");
    // Only trust an explicit "version X" here; build info (gcc 16.2.1) is noise.
    let explicit = regex::Regex::new(r"(?i)\bversion\s*:?\s*v?(\d+(?:\.\d+)*(?:-[0-9A-Za-z.]+)?)").ok()?;
    explicit.captures(&text).map(|c| c[1].to_string())
}

/// mangohud is a shell script; its version lives in the layer manifest.
fn mangohud_version(_bin: &Path) -> Option<String> {
    ["/usr/share/vulkan/implicit_layer.d", "/usr/share/vulkan/explicit_layer.d"]
        .iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().to_ascii_lowercase().contains("mangohud"))
        .find_map(|e| vk_layer_version(&e.path()))
}

fn vk_layer_version(p: &Path) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()?;
    let s = v.pointer("/layer/implementation_version")?;
    let s = s.as_str().map(str::to_string).unwrap_or_else(|| s.to_string());
    // implementation_version is often "1"; only report something meaningful.
    extract_version(&s).or_else(|| (s.len() > 1).then_some(s))
}

/// Steam installation roots (native, legacy symlink, Flatpak).
pub fn steam_roots() -> Vec<PathBuf> {
    let home = dirs::home_dir().unwrap_or_default();
    let mut roots: Vec<PathBuf> = [
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        home.join(".steam/root"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ]
    .into_iter()
    .filter(|p| p.is_dir())
    .collect();
    let mut seen = BTreeSet::new();
    roots.retain(|p| seen.insert(p.canonicalize().unwrap_or_else(|_| p.clone())));
    roots
}

fn library_folders(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![root.to_path_buf()];
    if let Ok(vdf) = std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf"))
        && let Ok(re) = regex::Regex::new(r#""path"\s+"([^"]+)""#)
    {
        out.extend(re.captures_iter(&vdf).map(|c| PathBuf::from(c[1].replace("\\\\", "\\"))));
    }
    out
}

/// Proton builds: `steamapps/common/Proton*` in every library + compatibilitytools.d.
pub fn proton_versions(roots: &[PathBuf]) -> Vec<String> {
    let mut found = BTreeSet::new();
    let mut seen_dirs = BTreeSet::new();
    let mut scan = |dir: PathBuf, only_proton: bool| {
        let key = dir.canonicalize().unwrap_or_else(|_| dir.clone());
        if !seen_dirs.insert(key) {
            return;
        }
        let Ok(rd) = std::fs::read_dir(&dir) else { return };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if !e.path().is_dir() || (only_proton && !name.starts_with("Proton")) {
                continue;
            }
            // compatibilitytools.d entries need a manifest to be real tools.
            if !only_proton && !e.path().join("compatibilitytool.vdf").is_file() && !e.path().join("proton").is_file() {
                continue;
            }
            found.insert(name);
        }
    };
    for root in roots {
        for lib in library_folders(root) {
            scan(lib.join("steamapps/common"), true);
        }
        scan(root.join("compatibilitytools.d"), false);
    }
    for sys in ["/usr/share/steam/compatibilitytools.d", "/usr/local/share/steam/compatibilitytools.d"] {
        scan(PathBuf::from(sys), false);
    }
    found.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_os_release() {
        let s = "NAME=\"Fedora Linux\"\nPRETTY_NAME=\"Fedora Linux 45 (KDE Plasma Desktop Edition)\"\nID=fedora\n";
        assert_eq!(os_release_field(s, "PRETTY_NAME").as_deref(), Some("Fedora Linux 45 (KDE Plasma Desktop Edition)"));
        assert_eq!(os_release_field(s, "ID").as_deref(), Some("fedora"));
        assert_eq!(os_release_field(s, "NOPE"), None);
    }

    #[test]
    fn extracts_versions() {
        assert_eq!(extract_version("gamescope version 3.16.29").as_deref(), Some("3.16.29"));
        assert_eq!(extract_version("nvidia-settings:  version 615.78.08").as_deref(), Some("615.78.08"));
        assert_eq!(extract_version("pkexec version 126").as_deref(), Some("126"));
        assert_eq!(extract_version("no digits here"), None);
        assert_eq!(extract_version("gamescope version  (gcc 16.2.1)").as_deref(), Some("16.2.1"));
        assert_eq!(extract_version("NVIDIA-SMI version  : 615.78.08").as_deref(), Some("615.78.08"));
        assert_eq!(extract_version("gamemode version v1.8.2").as_deref(), Some("1.8.2"));
    }

    #[test]
    fn finds_proton_dirs() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path().join("Steam");
        std::fs::create_dir_all(root.join("steamapps/common/Proton 11.0")).unwrap();
        std::fs::create_dir_all(root.join("steamapps/common/Proton - Experimental")).unwrap();
        std::fs::create_dir_all(root.join("steamapps/common/Half-Life")).unwrap();
        std::fs::create_dir_all(root.join("compatibilitytools.d/GE-Proton10-1")).unwrap();
        std::fs::write(root.join("compatibilitytools.d/GE-Proton10-1/compatibilitytool.vdf"), "").unwrap();
        std::fs::create_dir_all(root.join("compatibilitytools.d/junk")).unwrap();
        let other = t.path().join("Lib2");
        std::fs::create_dir_all(other.join("steamapps/common/Proton 9.0")).unwrap();
        std::fs::write(
            root.join("steamapps/libraryfolders.vdf"),
            format!("\"libraryfolders\"\n{{\n \"1\"\n {{\n  \"path\"  \"{}\"\n }}\n}}", other.display()),
        )
        .unwrap();
        let v = proton_versions(&[root]);
        assert_eq!(v, vec!["GE-Proton10-1", "Proton - Experimental", "Proton 11.0", "Proton 9.0"]);
    }
}
