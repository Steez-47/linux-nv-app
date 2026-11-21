//! In-game overlay window, global hotkey (XDG portal / X11 / external CLI),
//! tray, and system info. Owner: Claude-2 Opus.

use crate::error::{AppError, AppResult};
use crate::models::{OverlayStatus, SystemInfo};
use tauri::AppHandle;

/// Called once from setup(): register hotkey, prepare overlay window, tray icon.
pub fn init(_app: &AppHandle) {}

/// Called when settings change the hotkey.
pub fn on_hotkey_changed(_app: &AppHandle, _hotkey: &str) {}

/// Called from the single-instance plugin with argv of the second invocation
/// (e.g. `nv-control --toggle-overlay`).
pub fn handle_cli(_app: &AppHandle, _argv: &[String]) {}

#[tauri::command]
pub async fn overlay_toggle(app: AppHandle) -> AppResult<OverlayStatus> {
    let _ = app;
    Err(AppError::NotImplemented("overlay_toggle"))
}

#[tauri::command]
pub async fn overlay_set_visible(app: AppHandle, visible: bool) -> AppResult<OverlayStatus> {
    let _ = (app, visible);
    Err(AppError::NotImplemented("overlay_set_visible"))
}

#[tauri::command]
pub async fn overlay_status(app: AppHandle) -> AppResult<OverlayStatus> {
    let _ = app;
    Err(AppError::NotImplemented("overlay_status"))
}

#[tauri::command]
pub async fn system_info() -> AppResult<SystemInfo> {
    Err(AppError::NotImplemented("system_info"))
}
