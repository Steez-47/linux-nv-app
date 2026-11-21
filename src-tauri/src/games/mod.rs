//! Game discovery, DLSS libraries, launch profiles, and active-game detection.

mod active;
mod discovery;
mod dlss;
mod files;
mod launcher;
mod profiles;
mod releases;
mod steam;
mod vdf;

use crate::{
    error::{AppError, AppResult},
    models::{
        ActiveGame, Control, DlssKind, DlssLibrary, DlssRelease, EVENT_PROFILE_CHANGED, Game,
        LaunchPreview, LauncherStatus,
    },
};
use parking_lot::Mutex;
use serde_json::Value;
use tauri::{AppHandle, Emitter};

pub use active::{detect_active_game, spawn_active_game_watcher};
pub use launcher::run as run_launcher;

static LIBRARY_LOCK: Mutex<()> = Mutex::new(());

/// Look up a game from the discovery cache, filling it if needed.
pub fn find_game(game_id: &str) -> AppResult<Game> {
    discovery::list(false)
        .into_iter()
        .find(|game| game.id == game_id)
        .ok_or_else(|| AppError::NotFound(format!("Game not found: {game_id}")))
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> AppResult<T> + Send + 'static,
) -> AppResult<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| AppError::Other(error.to_string()))?
}

#[tauri::command]
pub async fn games_list(refresh: bool) -> AppResult<Vec<Game>> {
    blocking(move || Ok(discovery::list(refresh))).await
}

#[tauri::command]
pub async fn game_get(game_id: String) -> AppResult<Game> {
    blocking(move || find_game(&game_id)).await
}

#[tauri::command]
pub async fn active_game() -> AppResult<Option<ActiveGame>> {
    blocking(|| Ok(detect_active_game())).await
}

fn scan_and_update(game: &Game) -> Vec<DlssLibrary> {
    let libraries = dlss::scan(game);
    discovery::update(&game.id, |cached| cached.dlss = dlss::summary(&libraries));
    libraries
}

#[tauri::command]
pub async fn dlss_scan(game_id: String) -> AppResult<Vec<DlssLibrary>> {
    blocking(move || {
        let _lock = LIBRARY_LOCK.lock();
        Ok(scan_and_update(&find_game(&game_id)?))
    })
    .await
}

/// platform: "windows" | "linux"
#[tauri::command]
pub async fn dlss_releases(
    kind: DlssKind,
    platform: String,
    refresh: bool,
) -> AppResult<Vec<DlssRelease>> {
    releases::list(kind, platform, refresh).await
}

/// Download a verified library into the local cache.
#[tauri::command]
pub async fn dlss_download(
    app: AppHandle,
    kind: DlssKind,
    version: String,
    platform: String,
) -> AppResult<DlssRelease> {
    releases::download(app, kind, version, platform).await
}

/// Replace the game's library, preserving its original contents as a backup.
#[tauri::command]
pub async fn dlss_swap(
    app: AppHandle,
    game_id: String,
    kind: DlssKind,
    version: String,
) -> AppResult<DlssLibrary> {
    let (game, target) = blocking(move || {
        let game = find_game(&game_id)?;
        dlss::require_stopped(&game)?;
        let target = dlss::target(&game, kind, false)?;
        Ok((game, target))
    })
    .await?;
    let platform = if target.file_name.to_ascii_lowercase().ends_with(".dll") {
        "windows"
    } else {
        "linux"
    };
    let release = releases::download(app, kind, version, platform.into()).await?;
    let source = releases::destination(&release)?;
    blocking(move || {
        let _lock = LIBRARY_LOCK.lock();
        dlss::require_stopped(&game)?;
        let library = dlss::replace(&game, &target, &source, false)?;
        scan_and_update(&game);
        Ok(library)
    })
    .await
}

#[tauri::command]
pub async fn dlss_restore(game_id: String, kind: DlssKind) -> AppResult<DlssLibrary> {
    blocking(move || {
        let _lock = LIBRARY_LOCK.lock();
        let game = find_game(&game_id)?;
        dlss::require_stopped(&game)?;
        let target = dlss::target(&game, kind, true)?;
        let source = files::backup_path(std::path::Path::new(&target.path));
        let library = dlss::replace(&game, &target, &source, true)?;
        scan_and_update(&game);
        Ok(library)
    })
    .await
}

/// profile_id: "global" or a game id.
#[tauri::command]
pub async fn profile_controls(profile_id: String) -> AppResult<Vec<Control>> {
    blocking(move || profiles::list(&profile_id)).await
}

fn profile_changed(app: &AppHandle, profile_id: &str) {
    if let Err(error) = app.emit(EVENT_PROFILE_CHANGED, profile_id) {
        log::debug!("Could not emit profile change: {error}");
    }
}

/// value = null in a game profile => inherit from global.
#[tauri::command]
pub async fn profile_set_control(
    app: AppHandle,
    profile_id: String,
    id: String,
    value: Value,
) -> AppResult<Control> {
    blocking(move || {
        let (control, changed) = profiles::set(&profile_id, &id, value)?;
        if changed {
            profile_changed(&app, &profile_id);
        }
        Ok(control)
    })
    .await
}

#[tauri::command]
pub async fn profile_reset(app: AppHandle, profile_id: String) -> AppResult<Vec<Control>> {
    blocking(move || {
        let (controls, changed) = profiles::reset(&profile_id)?;
        if changed {
            profile_changed(&app, &profile_id);
        }
        Ok(controls)
    })
    .await
}

#[tauri::command]
pub async fn launch_preview(profile_id: String) -> AppResult<LaunchPreview> {
    blocking(move || profiles::preview(&profile_id)).await
}

#[tauri::command]
pub async fn launcher_status() -> AppResult<LauncherStatus> {
    blocking(launcher::status).await
}

#[tauri::command]
pub async fn launcher_install(game_id: String) -> AppResult<Game> {
    blocking(move || launcher::change(&game_id, true)).await
}

#[tauri::command]
pub async fn launcher_uninstall(game_id: String) -> AppResult<Game> {
    blocking(move || launcher::change(&game_id, false)).await
}
