//! Game discovery, DLSS library management, launch profiles, launcher wrapper,
//! and active-game detection. Owner: GPT 6.2 Sol. Replace stubs; keep names/signatures.

use crate::error::{AppError, AppResult};
use crate::models::{ActiveGame, Control, DlssKind, DlssLibrary, DlssRelease, Game, LaunchPreview, LauncherStatus};
use serde_json::Value;
use tauri::AppHandle;

/// Public helper for other modules (gamesettings, overlay): look up a game by id.
pub fn find_game(game_id: &str) -> AppResult<Game> {
    Err(AppError::NotFound(format!("game {game_id}")))
}

/// Public helper: currently running game, if any (scans /proc). Cheap enough to call ~1/s.
pub fn detect_active_game() -> Option<ActiveGame> {
    None
}

/// Called once from setup(): watches for game start/stop and emits EVENT_ACTIVE_GAME.
pub fn spawn_active_game_watcher(_app: AppHandle) {}

#[tauri::command]
pub async fn games_list(refresh: bool) -> AppResult<Vec<Game>> {
    let _ = refresh;
    Err(AppError::NotImplemented("games_list"))
}

#[tauri::command]
pub async fn game_get(game_id: String) -> AppResult<Game> {
    find_game(&game_id)
}

#[tauri::command]
pub async fn active_game() -> AppResult<Option<ActiveGame>> {
    Ok(detect_active_game())
}

#[tauri::command]
pub async fn dlss_scan(game_id: String) -> AppResult<Vec<DlssLibrary>> {
    let _ = game_id;
    Err(AppError::NotImplemented("dlss_scan"))
}

/// platform: "windows" | "linux"
#[tauri::command]
pub async fn dlss_releases(kind: DlssKind, platform: String, refresh: bool) -> AppResult<Vec<DlssRelease>> {
    let _ = (kind, platform, refresh);
    Err(AppError::NotImplemented("dlss_releases"))
}

/// Downloads into the local library cache, emitting EVENT_DLSS_DOWNLOAD_PROGRESS.
#[tauri::command]
pub async fn dlss_download(app: AppHandle, kind: DlssKind, version: String, platform: String) -> AppResult<DlssRelease> {
    let _ = (app, kind, version, platform);
    Err(AppError::NotImplemented("dlss_download"))
}

/// Replaces the game's library with `version` (downloading if needed), backing up the original once.
#[tauri::command]
pub async fn dlss_swap(app: AppHandle, game_id: String, kind: DlssKind, version: String) -> AppResult<DlssLibrary> {
    let _ = (app, game_id, kind, version);
    Err(AppError::NotImplemented("dlss_swap"))
}

#[tauri::command]
pub async fn dlss_restore(game_id: String, kind: DlssKind) -> AppResult<DlssLibrary> {
    let _ = (game_id, kind);
    Err(AppError::NotImplemented("dlss_restore"))
}

/// profile_id: "global" or a game id.
#[tauri::command]
pub async fn profile_controls(profile_id: String) -> AppResult<Vec<Control>> {
    let _ = profile_id;
    Err(AppError::NotImplemented("profile_controls"))
}

/// value = null in a game profile => inherit from global.
#[tauri::command]
pub async fn profile_set_control(app: AppHandle, profile_id: String, id: String, value: Value) -> AppResult<Control> {
    let _ = (app, profile_id, id, value);
    Err(AppError::NotImplemented("profile_set_control"))
}

#[tauri::command]
pub async fn profile_reset(app: AppHandle, profile_id: String) -> AppResult<Vec<Control>> {
    let _ = (app, profile_id);
    Err(AppError::NotImplemented("profile_reset"))
}

#[tauri::command]
pub async fn launch_preview(profile_id: String) -> AppResult<LaunchPreview> {
    let _ = profile_id;
    Err(AppError::NotImplemented("launch_preview"))
}

#[tauri::command]
pub async fn launcher_status() -> AppResult<LauncherStatus> {
    Err(AppError::NotImplemented("launcher_status"))
}

/// Writes `nv-control-run %command%` into Steam launch options for the game.
/// Must refuse (AppError::InvalidInput with a clear message) while Steam is running.
#[tauri::command]
pub async fn launcher_install(game_id: String) -> AppResult<Game> {
    let _ = game_id;
    Err(AppError::NotImplemented("launcher_install"))
}

#[tauri::command]
pub async fn launcher_uninstall(game_id: String) -> AppResult<Game> {
    let _ = game_id;
    Err(AppError::NotImplemented("launcher_uninstall"))
}
