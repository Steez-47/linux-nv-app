//! In-game settings: config-file discovery, generic INI/XML/JSON/CFG/VDF editing with
//! backups, and curated per-game descriptors. Owner: Claude-2 Sonnet.
//!
//! Layout: `discovery` (find files), `formats/*` (format-preserving parsers/editors),
//! `store` + `backup` (atomic writes, `.nvctl-bak`), `known` + `known/*.json` (curated
//! descriptors). The `#[tauri::command]`s at the bottom resolve the game through
//! `crate::games::find_game` and delegate to env-parameterised core functions that tests
//! drive directly with a `&Game`.

pub mod backup;
pub mod discovery;
pub mod formats;
pub mod known;
pub mod locate;
pub mod store;

use crate::error::{AppError, AppResult};
use crate::models::{ConfigEdit, ConfigEntry, ConfigFile, ConfigFormat, Control, Game};
use locate::Env;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;

/// (game id, file id) → path, filled by discovery. File ids are only ever resolved through
/// this map or a fresh discovery, never from UI-supplied paths.
type Registry = HashMap<(String, String), (PathBuf, ConfigFormat)>;
static REGISTRY: Lazy<Mutex<Registry>> = Lazy::new(Default::default);

/// Used by the games module to set `Game::has_known_settings` (name / app-id match only;
/// see [`known::has_known_settings_for`] for the file-aware check incl. generic Unreal).
pub fn has_known_settings(app_id: Option<&str>, name: &str) -> bool {
    known::has_known_settings(app_id, name)
}

// ───────────────────────────────── core (testable) ─────────────────────────────────

pub fn list_files(game: &Game, env: &Env) -> Vec<ConfigFile> {
    let known = known::known_files(game, env);
    let files = discovery::discover(game, env, &known);
    let mut reg = REGISTRY.lock();
    reg.retain(|(g, _), _| g != &game.id);
    for f in &files {
        reg.insert((game.id.clone(), f.id.clone()), (PathBuf::from(&f.path), f.format));
    }
    files
}

/// Resolves a UI-supplied file id to a path that discovery found for this game.
pub fn resolve_file(game: &Game, env: &Env, file_id: &str) -> AppResult<(PathBuf, ConfigFormat)> {
    if let Some(hit) = REGISTRY.lock().get(&(game.id.clone(), file_id.to_string())).cloned()
        && hit.0.is_file()
    {
        return Ok(hit);
    }
    list_files(game, env);
    REGISTRY
        .lock()
        .get(&(game.id.clone(), file_id.to_string()))
        .cloned()
        .ok_or_else(|| AppError::NotFound("that config file does not belong to this game (or no longer exists)".into()))
}

pub fn read(game: &Game, env: &Env, file_id: &str) -> AppResult<Vec<ConfigEntry>> {
    let (path, format) = resolve_file(game, env, file_id)?;
    store::read_entries(&path, format)
}

pub fn write(game: &Game, env: &Env, file_id: &str, edits: &[ConfigEdit]) -> AppResult<Vec<ConfigEntry>> {
    let (path, format) = resolve_file(game, env, file_id)?;
    store::write_edits(&path, format, edits)
}

pub fn restore(game: &Game, env: &Env, file_id: &str) -> AppResult<Vec<ConfigEntry>> {
    let (path, format) = resolve_file(game, env, file_id)?;
    store::restore(&path, format)
}

// ─────────────────────────────────── commands ───────────────────────────────────

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> AppResult<T> + Send + 'static) -> AppResult<T> {
    tokio::task::spawn_blocking(f).await.map_err(|e| AppError::Other(format!("background task failed: {e}")))?
}

fn game_and_env(game_id: &str) -> AppResult<(Game, Env)> {
    Ok((crate::games::find_game(game_id)?, Env::real()))
}

#[tauri::command]
pub async fn game_config_files(game_id: String) -> AppResult<Vec<ConfigFile>> {
    let (game, env) = game_and_env(&game_id)?;
    blocking(move || Ok(list_files(&game, &env))).await
}

#[tauri::command]
pub async fn config_read(game_id: String, file_id: String) -> AppResult<Vec<ConfigEntry>> {
    let (game, env) = game_and_env(&game_id)?;
    blocking(move || read(&game, &env, &file_id)).await
}

#[tauri::command]
pub async fn config_write(game_id: String, file_id: String, edits: Vec<ConfigEdit>) -> AppResult<Vec<ConfigEntry>> {
    let (game, env) = game_and_env(&game_id)?;
    blocking(move || write(&game, &env, &file_id, &edits)).await
}

#[tauri::command]
pub async fn config_restore(game_id: String, file_id: String) -> AppResult<Vec<ConfigEntry>> {
    let (game, env) = game_and_env(&game_id)?;
    blocking(move || restore(&game, &env, &file_id)).await
}

/// Curated, friendly controls for known games (empty Vec for unknown games).
#[tauri::command]
pub async fn game_settings(game_id: String) -> AppResult<Vec<Control>> {
    let (game, env) = game_and_env(&game_id)?;
    blocking(move || Ok(known::game_controls(&game, &env))).await
}

#[tauri::command]
pub async fn game_set_setting(game_id: String, id: String, value: Value) -> AppResult<Control> {
    let (game, env) = game_and_env(&game_id)?;
    blocking(move || known::set_setting(&game, &env, &id, &value)).await
}

/// Preset names available for a known game, e.g. ["low","medium","high","ultra"].
#[tauri::command]
pub async fn game_presets(game_id: String) -> AppResult<Vec<String>> {
    let (game, env) = game_and_env(&game_id)?;
    blocking(move || Ok(known::preset_names(&game, &env))).await
}

#[tauri::command]
pub async fn game_apply_preset(game_id: String, preset: String) -> AppResult<Vec<Control>> {
    let (game, env) = game_and_env(&game_id)?;
    blocking(move || known::apply_preset(&game, &env, &preset)).await
}

#[cfg(test)]
mod tests;
