//! In-game settings: config-file discovery, generic INI/XML/JSON/CFG editing with
//! backups, and curated per-game descriptors. Owner: Claude-2 Sonnet.

use crate::error::{AppError, AppResult};
use crate::models::{ConfigEdit, ConfigEntry, ConfigFile, Control};
use serde_json::Value;

/// Used by the games module to set `Game::has_known_settings`.
pub fn has_known_settings(app_id: Option<&str>, name: &str) -> bool {
    let _ = (app_id, name);
    false
}

#[tauri::command]
pub async fn game_config_files(game_id: String) -> AppResult<Vec<ConfigFile>> {
    let _ = game_id;
    Err(AppError::NotImplemented("game_config_files"))
}

#[tauri::command]
pub async fn config_read(game_id: String, file_id: String) -> AppResult<Vec<ConfigEntry>> {
    let _ = (game_id, file_id);
    Err(AppError::NotImplemented("config_read"))
}

#[tauri::command]
pub async fn config_write(game_id: String, file_id: String, edits: Vec<ConfigEdit>) -> AppResult<Vec<ConfigEntry>> {
    let _ = (game_id, file_id, edits);
    Err(AppError::NotImplemented("config_write"))
}

#[tauri::command]
pub async fn config_restore(game_id: String, file_id: String) -> AppResult<Vec<ConfigEntry>> {
    let _ = (game_id, file_id);
    Err(AppError::NotImplemented("config_restore"))
}

/// Curated, friendly controls for known games (empty Vec for unknown games).
#[tauri::command]
pub async fn game_settings(game_id: String) -> AppResult<Vec<Control>> {
    let _ = game_id;
    Err(AppError::NotImplemented("game_settings"))
}

#[tauri::command]
pub async fn game_set_setting(game_id: String, id: String, value: Value) -> AppResult<Control> {
    let _ = (game_id, id, value);
    Err(AppError::NotImplemented("game_set_setting"))
}

/// Preset names available for a known game, e.g. ["low","medium","high","ultra"].
#[tauri::command]
pub async fn game_presets(game_id: String) -> AppResult<Vec<String>> {
    let _ = game_id;
    Ok(vec![])
}

#[tauri::command]
pub async fn game_apply_preset(game_id: String, preset: String) -> AppResult<Vec<Control>> {
    let _ = (game_id, preset);
    Err(AppError::NotImplemented("game_apply_preset"))
}
