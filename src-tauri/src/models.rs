//! Shared data contract between the Rust backend and the Svelte UI.
//!
//! EVERY type here is mirrored 1:1 in `ui/src/lib/types.ts`. If you change a
//! type here, change it there in the same commit. Serde uses camelCase on the
//! wire for structs and kebab-case/lowercase for enum tags as annotated.
//!
//! Owner: integrator (Opus). Module owners may ADD fields/variants, but must not
//! rename or remove existing ones without coordinating.

use serde::{Deserialize, Serialize};
use serde_json::Value;

// ───────────────────────────── Generic controls ─────────────────────────────
//
// Every tweakable setting in the app (GPU, DLSS profile, game settings, app
// prefs) is described by a `Control`. The UI renders controls generically, so
// adding a new setting is a backend-only change.

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SelectOption {
    /// Value written back via `*_set_control`. Usually a string, may be a number.
    pub value: Value,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ControlKind {
    /// value: bool
    Toggle,
    /// value: number
    #[serde(rename_all = "camelCase")]
    Slider { min: f64, max: f64, step: f64, unit: Option<String> },
    /// value: one of options[].value
    Select { options: Vec<SelectOption> },
    /// value: string
    Text { placeholder: Option<String> },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ApplyTiming {
    /// Takes effect immediately (e.g. power limit, digital vibrance).
    Live,
    /// Takes effect the next time the game is launched (DLSS env overrides).
    NextLaunch,
    /// Needs the game/app to be restarted (config files read at startup).
    Restart,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Control {
    /// Stable id, e.g. "gpu.powerLimit", "dlss.sr.preset", "game.rdr2.vsync".
    pub id: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Grouping header in the UI, e.g. "Super Resolution", "Power", "Display".
    pub group: String,
    pub kind: ControlKind,
    /// Current effective value. `null` in a per-game profile means "inherit from global".
    pub value: Value,
    /// Factory/driver default.
    pub default: Value,
    /// False => render disabled with `unavailableReason` as tooltip.
    pub available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unavailable_reason: Option<String>,
    /// True => changing it triggers a pkexec/polkit prompt.
    pub requires_privilege: bool,
    pub apply_timing: ApplyTiming,
    /// True in per-game profiles if `value` is inherited from the global profile.
    #[serde(default)]
    pub inherited: bool,
    /// Show only when "Advanced" is toggled on in the UI.
    #[serde(default)]
    pub advanced: bool,
}

// ─────────────────────────────────── GPU ────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub index: u32,
    pub name: String,
    pub uuid: String,
    pub pci_bus_id: String,
    pub driver_version: String,
    pub cuda_version: Option<String>,
    pub vbios_version: Option<String>,
    pub architecture: Option<String>,
    pub memory_total_mb: u64,
    pub pcie_gen_max: Option<u32>,
    pub pcie_width_max: Option<u32>,
    pub power_limit_default_w: Option<f64>,
    pub power_limit_min_w: Option<f64>,
    pub power_limit_max_w: Option<f64>,
    pub fan_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuTelemetry {
    pub index: u32,
    pub timestamp_ms: u64,
    pub temperature_c: Option<u32>,
    pub gpu_util_pct: Option<u32>,
    pub mem_util_pct: Option<u32>,
    pub encoder_util_pct: Option<u32>,
    pub decoder_util_pct: Option<u32>,
    pub memory_used_mb: Option<u64>,
    pub memory_total_mb: Option<u64>,
    pub power_draw_w: Option<f64>,
    pub power_limit_w: Option<f64>,
    pub clock_graphics_mhz: Option<u32>,
    pub clock_memory_mhz: Option<u32>,
    pub clock_sm_mhz: Option<u32>,
    pub clock_video_mhz: Option<u32>,
    pub fan_speed_pct: Vec<u32>,
    /// "P0".."P15"
    pub pstate: Option<String>,
    pub pcie_gen_current: Option<u32>,
    pub pcie_width_current: Option<u32>,
    /// Human-readable throttle reasons, e.g. ["Power cap", "Thermal"].
    pub throttle_reasons: Vec<String>,
    /// Processes currently using the GPU.
    pub processes: Vec<GpuProcess>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuProcess {
    pub pid: u32,
    pub name: String,
    pub used_memory_mb: Option<u64>,
}

// ────────────────────────────────── Games ───────────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum GameSource {
    Steam,
    Heroic,
    Lutris,
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum GameRuntime {
    Native,
    Proton { version: Option<String> },
    Wine { version: Option<String> },
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum DlssKind {
    /// Super Resolution — nvngx_dlss.dll / libnvidia-ngx-dlss.so.*
    Sr,
    /// Frame Generation — nvngx_dlssg.dll
    Fg,
    /// Ray Reconstruction — nvngx_dlssd.dll
    Rr,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct DlssSummary {
    pub has_dlss: bool,
    pub sr_version: Option<String>,
    pub fg_version: Option<String>,
    pub rr_version: Option<String>,
    /// Version the Proton NGX updater downloaded into the prefix, if any.
    pub ngx_updater_sr_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    /// Stable id: "<source>:<appid-or-slug>", e.g. "steam:1174180".
    pub id: String,
    pub source: GameSource,
    pub app_id: Option<String>,
    pub name: String,
    pub install_dir: String,
    /// Wine/Proton prefix root (the dir containing `pfx/` for Steam, or the prefix itself).
    pub prefix_dir: Option<String>,
    pub runtime: GameRuntime,
    /// file:// path to a local cover image, or https URL. Portrait 600x900 preferred.
    pub cover_url: Option<String>,
    /// Wide hero/banner image if available.
    pub hero_url: Option<String>,
    pub size_bytes: Option<u64>,
    /// Unix seconds.
    pub last_played: Option<u64>,
    pub dlss: DlssSummary,
    /// True if Steam launch options already route through `nv-control-run`.
    pub launch_wrapper_installed: bool,
    /// True if a per-game profile exists (non-default settings).
    pub has_profile: bool,
    /// True if curated in-game settings are available (gamesettings module).
    pub has_known_settings: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DlssLibrary {
    pub kind: DlssKind,
    pub path: String,
    pub file_name: String,
    pub version: Option<String>,
    /// True if an original backup (`*.nvctl-bak`) exists next to it => restorable.
    pub has_backup: bool,
    pub backup_version: Option<String>,
    /// "game" = shipped in game dir; "ngx-updater" = Proton prefix download.
    pub origin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DlssRelease {
    pub kind: DlssKind,
    pub version: String,
    /// "windows" (Proton .dll) or "linux" (.so)
    pub platform: String,
    pub download_url: String,
    pub size_bytes: Option<u64>,
    pub sha256: Option<String>,
    /// True if already downloaded to the local library cache.
    pub cached: bool,
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EnvVar {
    pub key: String,
    pub value: String,
    /// Which control produced it (for UI explanation).
    pub source_control: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LaunchPreview {
    pub env: Vec<EnvVar>,
    /// Wrapper prefix commands, e.g. ["gamemoderun", "mangohud"].
    pub wrappers: Vec<String>,
    /// Exactly what to paste into Steam launch options.
    pub steam_launch_options: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LauncherStatus {
    pub wrapper_path: String,
    pub wrapper_exists: bool,
    pub steam_running: bool,
    /// Steam user ids found under userdata/ (for localconfig.vdf edits).
    pub steam_users: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ActiveGame {
    pub game_id: Option<String>,
    pub app_id: Option<String>,
    pub name: String,
    pub pid: u32,
    pub exe: String,
}

// ───────────────────────────── In-game settings ─────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ConfigFormat {
    Ini,
    Xml,
    Json,
    /// Source-engine / Quake style `key "value"` or `key value` lines.
    Cfg,
    Vdf,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConfigFile {
    /// Opaque id (stable hash of path), used in subsequent calls.
    pub id: String,
    pub path: String,
    /// Path shown in UI, e.g. "~/Documents/Rockstar Games/Red Dead Redemption 2/Settings/system.xml".
    pub display_path: String,
    pub format: ConfigFormat,
    pub size_bytes: u64,
    /// Unix seconds.
    pub modified: u64,
    pub has_backup: bool,
    /// True if the curated descriptor for this game references this file.
    pub known: bool,
    /// Heuristic score 0..100 of how likely this is a graphics/settings file.
    pub relevance: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConfigEntry {
    /// INI section / XML parent path / JSON pointer parent. Empty for top-level.
    pub section: String,
    pub key: String,
    pub value: String,
    /// Inferred type for nicer editing: "bool" | "int" | "float" | "string".
    pub value_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConfigEdit {
    pub section: String,
    pub key: String,
    pub value: String,
}

// ─────────────────────────────── Overlay / app ──────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum HotkeyBackend {
    /// xdg-desktop-portal GlobalShortcuts (Wayland: KDE, GNOME 48+, Hyprland).
    Portal,
    /// X11 key grab via tauri-plugin-global-shortcut.
    X11,
    /// No global hotkey: user must bind `nv-control --toggle-overlay` in DE settings.
    External,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OverlayStatus {
    pub visible: bool,
    pub hotkey: String,
    pub backend: HotkeyBackend,
    /// Command the user can bind manually as a fallback.
    pub toggle_command: String,
    pub active_game: Option<ActiveGame>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Noir,
    Harbor,
    Porcelain,
    Espresso,
    Paper,
    Evergreen,
    Bubblegum,
    Tropic,
    // Legacy values accepted for backwards compatibility with existing settings.json
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum OverlayPosition {
    Left,
    Right,
    Center,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// Accelerator string, e.g. "Alt+Z". Portal backend treats it as a preferred trigger.
    pub overlay_hotkey: String,
    pub overlay_position: OverlayPosition,
    /// 0.3..1.0
    pub overlay_opacity: f64,
    pub overlay_show_telemetry: bool,
    pub theme: ThemeMode,
    /// Legacy accent field kept for settings.json backwards compatibility.
    pub accent_color: String,
    pub reduce_transparency: bool,
    pub reduce_motion: bool,
    #[serde(default)]
    pub high_contrast: bool,
    pub telemetry_interval_ms: u64,
    pub start_minimized: bool,
    pub close_to_tray: bool,
    pub autostart: bool,
    /// "c" | "f"
    pub temperature_unit: String,
    /// Re-apply saved GPU controls (power limit, offsets, vibrance) on app start.
    pub apply_gpu_on_start: bool,
    pub check_dlss_updates: bool,
    #[serde(default = "check_app_updates_default")]
    pub check_app_updates: bool,
}

fn check_app_updates_default() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            overlay_hotkey: "Alt+Z".into(),
            overlay_position: OverlayPosition::Right,
            overlay_opacity: 0.92,
            overlay_show_telemetry: true,
            theme: ThemeMode::Noir,
            accent_color: "#f5f5f2".into(),
            reduce_transparency: false,
            reduce_motion: false,
            high_contrast: false,
            telemetry_interval_ms: 1000,
            start_minimized: false,
            close_to_tray: true,
            autostart: false,
            temperature_unit: "c".into(),
            apply_gpu_on_start: false,
            check_dlss_updates: true,
            check_app_updates: check_app_updates_default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToolStatus {
    pub name: String,
    pub installed: bool,
    pub version: Option<String>,
    pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub driver_version: Option<String>,
    pub kernel: String,
    pub distro: String,
    pub desktop: Option<String>,
    /// "wayland" | "x11" | "unknown"
    pub session_type: String,
    pub proton_versions: Vec<String>,
    /// gamemode, mangohud, gamescope, nvidia-settings, nvidia-smi, pkexec, vkbasalt
    pub tools: Vec<ToolStatus>,
}

// ───────────────────────────────── Events ───────────────────────────────────
// Event names emitted by the backend (payload type in comment):
pub const EVENT_TELEMETRY: &str = "nv://telemetry"; // Vec<GpuTelemetry>
pub const EVENT_OVERLAY_VISIBILITY: &str = "nv://overlay-visibility"; // bool
pub const EVENT_ACTIVE_GAME: &str = "nv://active-game"; // Option<ActiveGame>
pub const EVENT_DLSS_DOWNLOAD_PROGRESS: &str = "nv://dlss-download"; // DownloadProgress
pub const EVENT_SETTINGS_CHANGED: &str = "nv://settings-changed"; // AppSettings
pub const EVENT_PROFILE_CHANGED: &str = "nv://profile-changed"; // String (game id or "global")

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub kind: DlssKind,
    pub version: String,
    pub downloaded: u64,
    pub total: Option<u64>,
    pub done: bool,
    pub error: Option<String>,
}

/// The id used for the global (all games) profile.
pub const GLOBAL_PROFILE_ID: &str = "global";
