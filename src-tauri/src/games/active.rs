use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    time::Duration,
};

use tauri::{AppHandle, Emitter};

use super::discovery;
use crate::models::{ActiveGame, EVENT_ACTIVE_GAME, Game, GameSource};

fn user_processes() -> impl Iterator<Item = (u32, PathBuf)> {
    let uid = fs::metadata("/proc/self").ok().map(|meta| meta.uid());
    fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(move |entry| {
            let pid = entry.file_name().to_str()?.parse().ok()?;
            let path = entry.path();
            (Some(path.metadata().ok()?.uid()) == uid).then_some((pid, path))
        })
}

pub(super) fn steam_running() -> bool {
    user_processes().any(|(_, proc)| {
        fs::read_to_string(proc.join("comm"))
            .is_ok_and(|comm| matches!(comm.trim(), "steam" | "steamwebhelper"))
    })
}

fn ignored(name: &str) -> bool {
    matches!(
        name,
        "steam"
            | "steamwebhelper"
            | "steamservice"
            | "reaper"
            | "nv-control-run"
            | "pressure-vessel-wrap"
            | "pv-bwrap"
            | "steam-runtime-launcher-service"
            | "wineserver"
            | "wineserver64"
            | "services.exe"
            | "winedevice.exe"
            | "plugplay.exe"
            | "rpcss.exe"
            | "explorer.exe"
            | "svchost.exe"
            | "conhost.exe"
            | "start.exe"
            | "steam.exe"
            | "gamemoderun"
            | "mangohud"
            | "gamescope"
    )
}

fn app_id(environ: &[u8]) -> Option<&str> {
    let mut game_id = None;
    for entry in environ.split(|&byte| byte == 0) {
        if let Some(id) = entry.strip_prefix(b"SteamAppId=").and_then(steam_id) {
            return Some(id);
        }
        if let Some(id) = entry.strip_prefix(b"SteamGameId=").and_then(steam_id) {
            game_id = Some(id);
        }
    }
    game_id
}

pub(super) fn steam_id(id: &[u8]) -> Option<&str> {
    (!id.is_empty() && id.iter().all(u8::is_ascii_digit) && id.iter().any(|&digit| digit != b'0'))
        .then(|| std::str::from_utf8(id).ok())
        .flatten()
}

fn under_install(path: &Path, install: &Path, canonical: Option<&Path>) -> bool {
    path.is_absolute()
        && (path.starts_with(install) || canonical.is_some_and(|dir| path.starts_with(dir)))
}

fn matches(games: &[Game], include_unknown: bool) -> Vec<(u8, ActiveGame)> {
    let installs: Vec<_> = games
        .iter()
        .map(|game| {
            let path = Path::new(&game.install_dir);
            (game, path, path.canonicalize().ok())
        })
        .collect();
    user_processes()
        .filter_map(|(pid, proc)| {
            let exe = fs::read_link(proc.join("exe")).ok();
            let comm = fs::read_to_string(proc.join("comm")).ok()?;
            let comm = comm.trim();
            if ignored(comm)
                || exe
                    .as_deref()
                    .and_then(Path::file_name)
                    .and_then(|name| name.to_str())
                    .is_some_and(ignored)
            {
                return None;
            }

            let command = fs::read(proc.join("cmdline")).unwrap_or_default();
            if command.is_empty() {
                return None;
            }
            let first_arg = command
                .split(|&b| b == 0)
                .next()
                .and_then(|arg| std::str::from_utf8(arg).ok());
            let arg_path = first_arg.map(Path::new);
            if first_arg
                .and_then(|arg| arg.rsplit(['/', '\\']).next())
                .is_some_and(ignored)
            {
                return None;
            }
            let environ = fs::read(proc.join("environ")).unwrap_or_default();
            let id = app_id(&environ);
            let by_install = installs
                .iter()
                .filter(|(_, install, canonical)| {
                    [exe.as_deref(), arg_path]
                        .into_iter()
                        .flatten()
                        .any(|path| under_install(path, install, canonical.as_deref()))
                })
                .max_by_key(|(_, install, _)| install.as_os_str().len())
                .map(|(game, _, _)| *game);
            let game = by_install.or_else(|| {
                games.iter().find(|game| {
                    id.is_some() && game.source == GameSource::Steam && game.app_id.as_deref() == id
                })
            });
            if game.is_none() && !(include_unknown && id.is_some()) {
                return None;
            }
            let windows_exe = comm.to_ascii_lowercase().ends_with(".exe");
            let rank = if by_install.is_some() {
                2
            } else {
                u8::from(windows_exe)
            };
            Some((
                rank,
                ActiveGame {
                    game_id: game.map(|game| game.id.clone()),
                    app_id: game
                        .and_then(|game| game.app_id.as_deref())
                        .or(id)
                        .map(str::to_owned),
                    name: game.map_or_else(|| comm.to_owned(), |game| game.name.clone()),
                    pid,
                    exe: if windows_exe {
                        first_arg.unwrap_or(comm).to_owned()
                    } else {
                        exe.as_deref()
                            .and_then(Path::to_str)
                            .unwrap_or(comm)
                            .to_owned()
                    },
                },
            ))
        })
        .collect()
}

pub fn detect_active_game() -> Option<ActiveGame> {
    matches(&discovery::list(false), true)
        .into_iter()
        .max_by_key(|(rank, game)| (*rank, game.pid))
        .map(|(_, game)| game)
}

pub(super) fn is_running(game: &Game) -> bool {
    !matches(std::slice::from_ref(game), false).is_empty()
}

pub fn spawn_active_game_watcher(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut previous = None;
        let mut ticks = tokio::time::interval(Duration::from_secs(2));
        ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticks.tick().await;
            let Ok(active) = tokio::task::spawn_blocking(detect_active_game).await else {
                continue;
            };
            let identity = active.as_ref().map(|game| {
                (
                    game.game_id.clone(),
                    game.app_id.clone(),
                    game.pid,
                    game.exe.clone(),
                )
            });
            if identity != previous {
                if let Err(error) = app.emit(EVENT_ACTIVE_GAME, &active) {
                    log::debug!("Could not emit active game: {error}");
                }
                previous = identity;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_steam_app_id_and_rejects_zero() {
        assert_eq!(app_id(b"SteamGameId=555\0SteamAppId=123\0"), Some("123"));
        assert_eq!(app_id(b"SteamAppId=0\0SteamGameId=555\0"), Some("555"));
        assert_eq!(app_id(b"SteamAppId=abc\0SteamGameId=0\0"), None);
    }
}
