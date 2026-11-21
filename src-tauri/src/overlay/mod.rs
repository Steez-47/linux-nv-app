//! In-game overlay window, global hotkey (XDG portal / X11 / external CLI),
//! tray, and system info. Owner: Claude-2 Opus.
//!
//! * `window`  – overlay placement/visibility (Tauri on X11, KWin scripting on Plasma Wayland)
//! * `hotkey`  – portal → X11 → external hotkey backends
//! * `sysinfo` – `system_info` collection

pub mod hotkey;
pub mod sysinfo;
pub mod window;

use crate::error::{AppError, AppResult};
use crate::models::{EVENT_OVERLAY_VISIBILITY, OverlayStatus, SystemInfo};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};

/// True once the tray icon exists (close-to-tray is only safe with a tray).
static TRAY_OK: AtomicBool = AtomicBool::new(false);
/// The first `handle_cli` call comes from setup() with the first instance's argv.
static FIRST_CLI: AtomicBool = AtomicBool::new(true);

/// Called once from setup(): register hotkey, prepare overlay window, tray icon.
pub fn init(app: &AppHandle) {
    if let Some(w) = window::overlay(app) {
        window::configure(&w);
        // Hide on close requests (e.g. Alt+F4) instead of destroying the overlay.
        let a = app.clone();
        let w2 = w.clone();
        w.on_window_event(move |e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                let _ = w2.hide();
                let _ = a.emit(EVENT_OVERLAY_VISIBILITY, false);
            }
        });
    } else {
        log::warn!("overlay window missing from tauri.conf.json");
    }

    match create_tray(app) {
        Ok(()) => TRAY_OK.store(true, Ordering::SeqCst),
        Err(e) => log::warn!("tray icon unavailable: {e}"),
    }

    if let Some(main) = app.get_webview_window(window::MAIN_LABEL) {
        let a = app.clone();
        let m = main.clone();
        main.on_window_event(move |e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                if crate::settings::get().close_to_tray && TRAY_OK.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = m.hide();
                } else {
                    // The hidden overlay window would otherwise keep the app alive.
                    a.exit(0);
                }
            }
        });
        if crate::settings::get().start_minimized && TRAY_OK.load(Ordering::SeqCst) {
            let _ = main.hide();
        }
    }

    hotkey::bind(app, &crate::settings::get().overlay_hotkey);
}

fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Open NV Control", true, None::<&str>)?;
    let toggle = MenuItem::with_id(app, "toggle-overlay", "Toggle overlay", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &toggle, &sep, &quit])?;
    let mut b = TrayIconBuilder::with_id("nv-control")
        .tooltip("NV Control")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, ev| match ev.id().as_ref() {
            "show" => window::show_main(app),
            "toggle-overlay" => {
                let _ = set_visible(app, !window::is_visible(app));
            }
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        b = b.icon(icon.clone());
    }
    b.build(app)?;
    Ok(())
}

/// Called when settings change the hotkey.
pub fn on_hotkey_changed(app: &AppHandle, hotkey: &str) {
    hotkey::bind(app, hotkey);
}

/// Called from the single-instance plugin with argv of the second invocation
/// (e.g. `nv-control --toggle-overlay`), and once from setup() with our own argv.
pub fn handle_cli(app: &AppHandle, argv: &[String]) {
    let first = FIRST_CLI.swap(false, Ordering::SeqCst);
    let mut handled = false;
    for arg in argv.iter().skip(1) {
        let r = match arg.as_str() {
            "--toggle-overlay" => set_visible(app, !window::is_visible(app)).map(|_| ()),
            "--show-overlay" => set_visible(app, true).map(|_| ()),
            "--hide-overlay" => set_visible(app, false).map(|_| ()),
            "--show" => {
                window::show_main(app);
                Ok(())
            }
            _ => continue,
        };
        handled = true;
        if let Err(e) = r {
            log::warn!("{arg}: {e}");
        }
    }
    // Launching the app again with no flags brings the main window forward.
    if !handled && !first {
        window::show_main(app);
    }
}

/// Toggle from a global hotkey callback (any thread).
pub(crate) fn toggle_from_hotkey(app: &AppHandle) {
    if let Err(e) = set_visible(app, !window::is_visible(app)) {
        log::warn!("overlay toggle failed: {e}");
    }
}

fn set_visible(app: &AppHandle, visible: bool) -> AppResult<OverlayStatus> {
    if window::overlay(app).is_none() {
        return Err(AppError::NotFound("The overlay window is not available".into()));
    }
    let r = if visible { window::show(app) } else { window::hide(app) };
    r.map_err(|e| AppError::Other(format!("Couldn't {} the overlay: {e}", if visible { "show" } else { "hide" })))?;
    let _ = app.emit(EVENT_OVERLAY_VISIBILITY, visible);
    Ok(status(app, Some(visible)))
}

fn base_warning() -> String {
    let gamescope = std::env::var_os("GAMESCOPE_WAYLAND_DISPLAY").is_some()
        || std::env::var("XDG_CURRENT_DESKTOP").map(|d| d.eq_ignore_ascii_case("gamescope")).unwrap_or(false);
    if gamescope {
        return "This is a gamescope session: gamescope composites games itself, so the overlay can't be drawn \
                over them. Use MangoHud for in-game stats."
            .into();
    }
    "The overlay appears over windowed and borderless-fullscreen games. Exclusive-fullscreen games (XWayland) may \
     cover it, and games running inside gamescope won't show it — switch the game to borderless if it doesn't appear."
        .into()
}

fn status(app: &AppHandle, visible: Option<bool>) -> OverlayStatus {
    let (backend, hk_warning, bound) = hotkey::snapshot();
    let settings = crate::settings::get();
    let warning = match hk_warning {
        Some(w) => format!("{w} {}", base_warning()),
        None => base_warning(),
    };
    OverlayStatus {
        visible: visible.unwrap_or_else(|| window::is_visible(app)),
        hotkey: bound.unwrap_or(settings.overlay_hotkey),
        backend,
        toggle_command: hotkey::TOGGLE_COMMAND.into(),
        active_game: crate::games::detect_active_game(),
        warning: Some(warning),
    }
}

#[tauri::command]
pub async fn overlay_toggle(app: AppHandle) -> AppResult<OverlayStatus> {
    set_visible(&app, !window::is_visible(&app))
}

#[tauri::command]
pub async fn overlay_set_visible(app: AppHandle, visible: bool) -> AppResult<OverlayStatus> {
    set_visible(&app, visible)
}

#[tauri::command]
pub async fn overlay_status(app: AppHandle) -> AppResult<OverlayStatus> {
    Ok(status(&app, None))
}

#[tauri::command]
pub async fn system_info() -> AppResult<SystemInfo> {
    tauri::async_runtime::spawn_blocking(sysinfo::collect)
        .await
        .map_err(|e| AppError::Other(format!("system info task failed: {e}")))
}

#[cfg(test)]
mod live {
    #[test]
    #[ignore = "reads the real system"]
    fn live_system_info() {
        let s = super::sysinfo::collect();
        println!("{}", serde_json::to_string_pretty(&s).unwrap());
    }
}
