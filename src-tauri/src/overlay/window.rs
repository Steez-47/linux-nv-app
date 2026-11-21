//! Overlay window placement & visibility.
//!
//! X11 (and XWayland): Tauri's set_position/set_size on the monitor under the cursor.
//! KDE Plasma Wayland: Wayland clients can't position themselves, so we ask KWin
//! through its scripting D-Bus API to place the window, keep it above, put it on
//! all desktops and activate it (so keyboard input works).
//! Other Wayland compositors: size is applied, position is up to the compositor.

use crate::models::OverlayPosition;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

pub const OVERLAY_LABEL: &str = "overlay";
pub const MAIN_LABEL: &str = "main";
/// Must match the overlay window `title` in tauri.conf.json (KWin matches on it).
pub const OVERLAY_TITLE: &str = "NV Control Overlay";

/// Logical sizes.
pub const PANEL_WIDTH: f64 = 420.0;
pub const CARD_WIDTH: f64 = 560.0;
pub const CARD_HEIGHT: f64 = 760.0;

pub fn overlay(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(OVERLAY_LABEL)
}

pub fn is_kde_wayland() -> bool {
    crate::gpu::nvsettings::session_type() == "wayland"
        && std::env::var("XDG_CURRENT_DESKTOP").map(|d| d.to_ascii_uppercase().contains("KDE")).unwrap_or(false)
}

/// One-time window flags.
pub fn configure(w: &WebviewWindow) {
    let _ = w.set_always_on_top(true);
    let _ = w.set_visible_on_all_workspaces(true);
    let _ = w.set_ignore_cursor_events(false);
    let _ = w.set_skip_taskbar(true);
    let _ = w.set_decorations(false);
    let _ = w.set_resizable(false);
}

/// Geometry in physical pixels for the given monitor.
pub fn geometry(
    pos: OverlayPosition,
    mon_pos: (i32, i32),
    mon_size: (u32, u32),
    scale: f64,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let (mx, my) = mon_pos;
    let (mw, mh) = mon_size;
    match pos {
        OverlayPosition::Left | OverlayPosition::Right => {
            let w = ((PANEL_WIDTH * scale).round() as u32).min(mw);
            let x = if pos == OverlayPosition::Left { mx } else { mx + (mw - w) as i32 };
            (PhysicalPosition::new(x, my), PhysicalSize::new(w, mh))
        }
        OverlayPosition::Center => {
            let w = ((CARD_WIDTH * scale).round() as u32).min(mw);
            let h = ((CARD_HEIGHT * scale).round() as u32).min(mh);
            (
                PhysicalPosition::new(mx + ((mw - w) / 2) as i32, my + ((mh - h) / 2) as i32),
                PhysicalSize::new(w, h),
            )
        }
    }
}

/// Position/size the window on the monitor with the cursor (fallback: primary).
fn place_with_tauri(app: &AppHandle, w: &WebviewWindow, pos: OverlayPosition) {
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten())
        .or_else(|| w.current_monitor().ok().flatten());
    let Some(m) = monitor else { return };
    let (p, s) = geometry(pos, (m.position().x, m.position().y), (m.size().width, m.size().height), m.scale_factor());
    let _ = w.set_size(s);
    let _ = w.set_position(p);
}

pub fn show(app: &AppHandle) -> tauri::Result<()> {
    let Some(w) = overlay(app) else { return Ok(()) };
    let pos = crate::settings::get().overlay_position;
    configure(&w);
    place_with_tauri(app, &w, pos);
    w.show()?;
    let _ = w.set_always_on_top(true);
    let _ = w.unminimize();
    let _ = w.set_focus();
    if is_kde_wayland() {
        tauri::async_runtime::spawn(async move {
            // Wait for the surface to be mapped, then place it; run twice to
            // cover a slow first map.
            for delay in [60u64, 350] {
                tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
                if let Err(e) = kwin_place(pos, true).await {
                    log::debug!("KWin placement failed: {e}");
                    break;
                }
            }
        });
    }
    Ok(())
}

pub fn hide(app: &AppHandle) -> tauri::Result<()> {
    if let Some(w) = overlay(app) {
        w.hide()?;
    }
    Ok(())
}

pub fn is_visible(app: &AppHandle) -> bool {
    overlay(app).and_then(|w| w.is_visible().ok()).unwrap_or(false)
}

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(MAIN_LABEL) {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn kwin_script(pos: OverlayPosition, activate: bool) -> String {
    let pos = match pos {
        OverlayPosition::Left => "left",
        OverlayPosition::Right => "right",
        OverlayPosition::Center => "center",
    };
    format!(
        r#"(function () {{
  var PID = {pid}, TITLE = "{title}", POS = "{pos}", ACTIVATE = {activate};
  var PW = {pw}, CW = {cw}, CH = {ch};
  var list = workspace.windowList ? workspace.windowList() : workspace.clientList();
  var out = null;
  try {{ out = workspace.screenAt ? workspace.screenAt(workspace.cursorPos) : null; }} catch (e) {{}}
  if (!out) out = workspace.activeScreen;
  for (var i = 0; i < list.length; i++) {{
    var w = list[i];
    if (w.pid !== PID || String(w.caption).indexOf(TITLE) !== 0) continue;
    var g = out ? out.geometry : w.output.geometry;
    var r;
    if (POS === "left") r = {{ x: g.x, y: g.y, width: Math.min(PW, g.width), height: g.height }};
    else if (POS === "right") r = {{ x: g.x + g.width - Math.min(PW, g.width), y: g.y, width: Math.min(PW, g.width), height: g.height }};
    else {{
      var cw = Math.min(CW, g.width), ch = Math.min(CH, g.height);
      r = {{ x: g.x + Math.round((g.width - cw) / 2), y: g.y + Math.round((g.height - ch) / 2), width: cw, height: ch }};
    }}
    w.frameGeometry = r;
    w.keepAbove = true;
    w.onAllDesktops = true;
    w.skipTaskbar = true;
    w.skipPager = true;
    w.skipSwitcher = true;
    if (ACTIVATE) workspace.activeWindow = w;
  }}
}})();
"#,
        pid = std::process::id(),
        title = OVERLAY_TITLE,
        pos = pos,
        activate = activate,
        pw = PANEL_WIDTH,
        cw = CARD_WIDTH,
        ch = CARD_HEIGHT,
    )
}

/// Run a one-shot KWin script that places & activates the overlay window.
pub async fn kwin_place(pos: OverlayPosition, activate: bool) -> Result<(), String> {
    use ashpd::zbus;
    const PLUGIN: &str = "nvcontrol-overlay-place";
    let dir = crate::paths::cache_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join("kwin-overlay-place.js");
    std::fs::write(&file, kwin_script(pos, activate)).map_err(|e| e.to_string())?;

    let conn = zbus::Connection::session().await.map_err(|e| e.to_string())?;
    let scripting = zbus::Proxy::new(&conn, "org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting")
        .await
        .map_err(|e| e.to_string())?;
    let _: bool = scripting.call("unloadScript", &(PLUGIN,)).await.unwrap_or(false);
    let id: i32 = scripting
        .call("loadScript", &(file.to_string_lossy().as_ref(), PLUGIN))
        .await
        .map_err(|e| format!("loadScript: {e}"))?;
    if id < 0 {
        return Err("KWin refused to load the placement script".into());
    }
    // Plasma 6 exposes /Scripting/Script<N>; older versions /<N>.
    let mut ran = false;
    for path in [format!("/Scripting/Script{id}"), format!("/{id}")] {
        if let Ok(p) = zbus::Proxy::new(&conn, "org.kde.KWin", path.as_str(), "org.kde.kwin.Script").await
            && p.call::<_, _, ()>("run", &()).await.is_ok()
        {
            ran = true;
            break;
        }
    }
    if !ran {
        let _: () = scripting.call("start", &()).await.map_err(|e| format!("start: {e}"))?;
    }
    let _: bool = scripting.call("unloadScript", &(PLUGIN,)).await.unwrap_or(false);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_panel_geometry() {
        let (p, s) = geometry(OverlayPosition::Right, (0, 0), (2560, 1440), 1.0);
        assert_eq!((p.x, p.y, s.width, s.height), (2140, 0, 420, 1440));
        let (p, s) = geometry(OverlayPosition::Left, (2560, 0), (1920, 1080), 1.5);
        assert_eq!((p.x, p.y, s.width, s.height), (2560, 0, 630, 1080));
        let (p, s) = geometry(OverlayPosition::Center, (0, 0), (1920, 1080), 1.0);
        assert_eq!((p.x, p.y, s.width, s.height), (680, 160, 560, 760));
        // Tiny monitor clamps.
        let (_, s) = geometry(OverlayPosition::Center, (0, 0), (500, 400), 1.0);
        assert_eq!((s.width, s.height), (500, 400));
    }

    #[test]
    fn script_mentions_title_and_pid() {
        let s = kwin_script(OverlayPosition::Right, true);
        assert!(s.contains(OVERLAY_TITLE));
        assert!(s.contains(&std::process::id().to_string()));
        assert!(s.contains("POS = \"right\""));
    }
}
