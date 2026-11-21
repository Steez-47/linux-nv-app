//! Global hotkey for the overlay, in order of preference:
//! 1. XDG GlobalShortcuts portal (ashpd) — Wayland KDE/GNOME/Hyprland.
//! 2. X11 key grab (tauri-plugin-global-shortcut) when XDG_SESSION_TYPE=x11.
//! 3. External: the user binds `nv-control --toggle-overlay` in their DE.

use crate::models::HotkeyBackend;
use ashpd::desktop::global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut};
use ashpd::desktop::CreateSessionOptions;
use futures_util::StreamExt;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tokio::sync::oneshot;

pub const SHORTCUT_ID: &str = "toggle-overlay";
/// App id registered with the portal host registry (matches tauri.conf.json `identifier`).
pub const APP_ID: &str = "dev.nvcontrol.app";
pub const TOGGLE_COMMAND: &str = "nv-control --toggle-overlay";

#[derive(Debug)]
pub struct HotkeyState {
    pub backend: HotkeyBackend,
    pub warning: Option<String>,
    /// Trigger actually assigned by the desktop (portal), if reported.
    pub bound_trigger: Option<String>,
    /// Bumped on every (re)bind so stale async tasks don't overwrite newer state.
    generation: u64,
    cancel: Option<oneshot::Sender<()>>,
    x11_registered: Option<String>,
}

pub static STATE: Lazy<Mutex<HotkeyState>> = Lazy::new(|| {
    Mutex::new(HotkeyState {
        backend: HotkeyBackend::External,
        warning: None,
        bound_trigger: None,
        generation: 0,
        cancel: None,
        x11_registered: None,
    })
});

pub fn snapshot() -> (HotkeyBackend, Option<String>, Option<String>) {
    let s = STATE.lock();
    (s.backend, s.warning.clone(), s.bound_trigger.clone())
}

/// Convert a Tauri/Electron-style accelerator ("Alt+Z", "CmdOrCtrl+Shift+F12")
/// to an XDG shortcuts-spec trigger ("ALT+z", "CTRL+SHIFT+F12").
pub fn accel_to_portal(accel: &str) -> Option<String> {
    let parts: Vec<&str> = accel.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    let (key, mods) = parts.split_last()?;
    let mut flags = [false; 4]; // CTRL ALT SHIFT LOGO
    for m in mods {
        match m.to_ascii_lowercase().as_str() {
            "ctrl" | "control" | "cmdorctrl" | "commandorcontrol" | "cmdorcontrol" | "commandorctrl" => flags[0] = true,
            "alt" | "option" | "altgr" => flags[1] = true,
            "shift" => flags[2] = true,
            "super" | "meta" | "cmd" | "command" | "logo" | "win" | "windows" => flags[3] = true,
            _ => return None,
        }
    }
    let key = portal_key(key)?;
    let mut out: Vec<&str> = ["CTRL", "ALT", "SHIFT", "LOGO"]
        .iter()
        .zip(flags)
        .filter_map(|(n, on)| on.then_some(*n))
        .collect();
    out.push(&key);
    Some(out.join("+"))
}

fn portal_key(k: &str) -> Option<String> {
    // Accept DOM `code` forms too: KeyZ, Digit1, Numpad5.
    let k = k.strip_prefix("Key").filter(|r| r.len() == 1).unwrap_or(k);
    let k = k.strip_prefix("Digit").filter(|r| r.len() == 1).unwrap_or(k);
    if k.chars().count() == 1 {
        let c = k.chars().next()?;
        if c.is_ascii_alphanumeric() {
            return Some(c.to_ascii_lowercase().to_string());
        }
        return Some(
            match c {
                '`' => "grave",
                '-' => "minus",
                '=' => "equal",
                ',' => "comma",
                '.' => "period",
                '/' => "slash",
                '\\' => "backslash",
                ';' => "semicolon",
                '\'' => "apostrophe",
                '[' => "bracketleft",
                ']' => "bracketright",
                _ => return None,
            }
            .into(),
        );
    }
    let lower = k.to_ascii_lowercase();
    if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u8>().ok())
        && (1..=24).contains(&n)
    {
        return Some(format!("F{n}"));
    }
    if let Some(n) = lower.strip_prefix("numpad").and_then(|n| n.parse::<u8>().ok())
        && n <= 9
    {
        return Some(format!("KP_{n}"));
    }
    Some(
        match lower.as_str() {
            "space" => "space",
            "enter" | "return" => "Return",
            "esc" | "escape" => "Escape",
            "tab" => "Tab",
            "backspace" => "BackSpace",
            "delete" | "del" => "Delete",
            "insert" | "ins" => "Insert",
            "home" => "Home",
            "end" => "End",
            "pageup" => "Page_Up",
            "pagedown" => "Page_Down",
            "up" | "arrowup" => "Up",
            "down" | "arrowdown" => "Down",
            "left" | "arrowleft" => "Left",
            "right" | "arrowright" => "Right",
            "backquote" => "grave",
            "minus" => "minus",
            "equal" | "plus" => "equal",
            "comma" => "comma",
            "period" => "period",
            "slash" => "slash",
            "backslash" => "backslash",
            "semicolon" => "semicolon",
            "quote" => "apostrophe",
            "bracketleft" => "bracketleft",
            "bracketright" => "bracketright",
            "pause" => "Pause",
            "printscreen" | "print" => "Print",
            "scrolllock" => "Scroll_Lock",
            _ => return None,
        }
        .into(),
    )
}

/// Loose comparison of the trigger the desktop reports with the accelerator we asked for.
fn same_trigger(reported: &str, accel: &str) -> bool {
    let norm = |s: &str| {
        let mut p: Vec<String> = s
            .split('+')
            .map(|x| {
                let x = x.trim().to_ascii_lowercase();
                match x.as_str() {
                    "control" => "ctrl".into(),
                    "meta" | "super" | "logo" => "meta".into(),
                    _ => x,
                }
            })
            .collect();
        p.sort();
        p
    };
    norm(reported) == norm(accel)
}

fn set_state(generation: u64, backend: HotkeyBackend, warning: Option<String>, bound: Option<String>) {
    let mut s = STATE.lock();
    if s.generation == generation {
        s.backend = backend;
        s.warning = warning;
        s.bound_trigger = bound;
    }
}

/// (Re)bind the overlay hotkey. Non-blocking: the portal path runs async and may
/// wait for the user to approve the shortcut in a system dialog.
pub fn bind(app: &AppHandle, accel: &str) {
    let (cancel_tx, cancel_rx) = oneshot::channel();
    let generation = {
        let mut s = STATE.lock();
        s.generation += 1;
        if let Some(c) = s.cancel.take() {
            let _ = c.send(());
        }
        if let Some(old) = s.x11_registered.take() {
            let _ = app.global_shortcut().unregister(old.as_str());
        }
        s.backend = HotkeyBackend::Portal;
        s.warning = Some("Waiting for the desktop to register the shortcut…".into());
        s.bound_trigger = None;
        s.cancel = Some(cancel_tx);
        s.generation
    };

    let app = app.clone();
    let accel = accel.trim().to_string();
    tauri::async_runtime::spawn(async move {
        match run_portal(&app, &accel, generation, cancel_rx).await {
            Ok(()) => {}
            Err(e) => {
                log::info!("GlobalShortcuts portal unavailable ({e}); falling back");
                fallback(&app, &accel, generation, &e);
            }
        }
    });
}

fn fallback(app: &AppHandle, accel: &str, generation: u64, portal_err: &str) {
    if crate::gpu::nvsettings::session_type() == "x11" {
        let handler_app = app.clone();
        let res = app.global_shortcut().on_shortcut(accel, move |_app, _shortcut, ev| {
            if ev.state() == ShortcutState::Pressed {
                super::toggle_from_hotkey(&handler_app);
            }
        });
        match res {
            Ok(()) => {
                let mut s = STATE.lock();
                if s.generation == generation {
                    s.backend = HotkeyBackend::X11;
                    s.warning = None;
                    s.bound_trigger = Some(accel.to_string());
                    s.x11_registered = Some(accel.to_string());
                } else {
                    drop(s);
                    let _ = app.global_shortcut().unregister(accel);
                }
                return;
            }
            Err(e) => {
                set_state(
                    generation,
                    HotkeyBackend::External,
                    Some(format!(
                        "Couldn't grab {accel} on X11 ({e}). Bind `{TOGGLE_COMMAND}` in your desktop's shortcut settings."
                    )),
                    None,
                );
                return;
            }
        }
    }
    set_state(
        generation,
        HotkeyBackend::External,
        Some(format!(
            "Global shortcuts portal not available ({portal_err}). Bind `{TOGGLE_COMMAND}` to {accel} in your desktop's \
             keyboard shortcut settings."
        )),
        None,
    );
}

async fn run_portal(
    app: &AppHandle,
    accel: &str,
    generation: u64,
    mut cancel: oneshot::Receiver<()>,
) -> Result<(), String> {
    // Host (non-Flatpak) apps must register their app id before other portal calls,
    // and the portal only accepts ids that have a .desktop file.
    match ensure_desktop_entry() {
        Ok(true) => {
            // Give the portal's app-info cache a moment to notice the new file.
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        }
        Ok(false) => {}
        Err(e) => log::warn!("could not write {APP_ID}.desktop: {e}"),
    }
    if let Ok(id) = ashpd::AppID::try_from(APP_ID)
        && let Err(e) = ashpd::register_host_app(id).await
    {
        log::debug!("portal host registry: {e}");
    }
    let portal = GlobalShortcuts::new().await.map_err(|e| e.to_string())?;
    let session = portal.create_session(CreateSessionOptions::default()).await.map_err(|e| e.to_string())?;
    let trigger = accel_to_portal(accel);
    if trigger.is_none() {
        log::warn!("hotkey {accel:?} can't be expressed as a portal trigger; letting the desktop choose");
    }
    let shortcut = NewShortcut::new(SHORTCUT_ID, "Toggle the NV Control overlay").preferred_trigger(trigger.as_deref());
    let mut activated = portal.receive_activated().await.map_err(|e| e.to_string())?;

    let shortcuts = [shortcut];
    let request = tokio::select! {
        r = portal.bind_shortcuts(&session, &shortcuts, None, BindShortcutsOptions::default()) => r.map_err(|e| e.to_string())?,
        _ = &mut cancel => { let _ = session.close().await; return Ok(()); }
    };
    let bound = match request.response() {
        Ok(b) => b,
        Err(e) => {
            let _ = session.close().await;
            return Err(format!("shortcut was not approved: {e}"));
        }
    };
    let reported = bound
        .shortcuts()
        .iter()
        .find(|s| s.id() == SHORTCUT_ID)
        .map(|s| s.trigger_description().to_string())
        .filter(|t| !t.is_empty());
    let warning = match &reported {
        Some(t) if !same_trigger(t, accel) => Some(format!(
            "The desktop assigned {t} (not {accel}). Change it in System Settings → Shortcuts, under NV Control."
        )),
        None if bound.shortcuts().iter().all(|s| s.id() != SHORTCUT_ID) => {
            Some("The desktop didn't bind the shortcut. Assign it in System Settings → Shortcuts.".into())
        }
        _ => None,
    };
    log::info!("overlay hotkey bound via portal: {:?}", reported);
    set_state(generation, HotkeyBackend::Portal, warning, reported);

    loop {
        tokio::select! {
            ev = activated.next() => match ev {
                Some(a) if a.shortcut_id() == SHORTCUT_ID => super::toggle_from_hotkey(app),
                Some(_) => {}
                None => {
                    set_state(generation, HotkeyBackend::External,
                        Some(format!("Lost connection to the shortcuts portal. Bind `{TOGGLE_COMMAND}` in your desktop settings.")), None);
                    return Ok(());
                }
            },
            _ = &mut cancel => {
                let _ = session.close().await;
                return Ok(());
            }
        }
    }
}

/// Marker so we only ever rewrite desktop files we generated ourselves.
const GENERATED_MARKER: &str = "X-NVControl-Generated=true";

fn xdg_data_dirs() -> Vec<std::path::PathBuf> {
    let home = dirs::data_dir().unwrap_or_default();
    let sys = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    std::iter::once(home).chain(sys.split(':').filter(|s| !s.is_empty()).map(Into::into)).collect()
}

pub fn desktop_entry(exec: &str, icon: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=NV Control\nComment=NVIDIA control panel for Linux\n\
         Exec=\"{exec}\" %U\nIcon={icon}\nCategories=Settings;HardwareSettings;\nTerminal=false\n\
         StartupWMClass=nv-control\n# Generated so the desktop portal can identify the app (global shortcuts).\n\
         NoDisplay=true\n{GENERATED_MARKER}\n"
    )
}

/// Make sure `<APP_ID>.desktop` exists somewhere in XDG data dirs; writes a
/// hidden (NoDisplay) one to ~/.local/share/applications if not. Returns true
/// if a file was written.
pub fn ensure_desktop_entry() -> std::io::Result<bool> {
    let name = format!("{APP_ID}.desktop");
    let user_file = dirs::data_dir().unwrap_or_default().join("applications").join(&name);
    for dir in xdg_data_dirs() {
        let f = dir.join("applications").join(&name);
        if f.is_file() && f != user_file {
            return Ok(false); // installed by a package
        }
    }
    let exe = std::env::current_exe()?;
    let exec = exe.to_string_lossy().replace('"', "");
    let icon_path = crate::paths::data_dir().join(format!("{APP_ID}.png"));
    if !icon_path.is_file() {
        std::fs::create_dir_all(crate::paths::data_dir())?;
        std::fs::write(&icon_path, include_bytes!("../../icons/128x128.png"))?;
    }
    let body = desktop_entry(&exec, &icon_path.to_string_lossy());
    match std::fs::read_to_string(&user_file) {
        Ok(existing) if !existing.contains(GENERATED_MARKER) || existing == body => return Ok(false),
        _ => {}
    }
    std::fs::create_dir_all(user_file.parent().expect("has parent"))?;
    std::fs::write(&user_file, body)?;
    log::info!("wrote {}", user_file.display());
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entry_is_hidden_and_marked() {
        let e = desktop_entry("/opt/nv control/nv-control", "/x/icon.png");
        assert!(e.starts_with("[Desktop Entry]\n"));
        assert!(e.contains("Exec=\"/opt/nv control/nv-control\" %U\n"));
        assert!(e.contains("NoDisplay=true"));
        assert!(e.contains(GENERATED_MARKER));
    }

    #[test]
    fn converts_accelerators() {
        assert_eq!(accel_to_portal("Alt+Z").as_deref(), Some("ALT+z"));
        assert_eq!(accel_to_portal("CmdOrCtrl+Shift+F12").as_deref(), Some("CTRL+SHIFT+F12"));
        assert_eq!(accel_to_portal("Super+Alt+O").as_deref(), Some("ALT+LOGO+o"));
        assert_eq!(accel_to_portal("Ctrl+`").as_deref(), Some("CTRL+grave"));
        assert_eq!(accel_to_portal("Shift+KeyA").as_deref(), Some("SHIFT+a"));
        assert_eq!(accel_to_portal("Alt+Digit1").as_deref(), Some("ALT+1"));
        assert_eq!(accel_to_portal("Ctrl+PageDown").as_deref(), Some("CTRL+Page_Down"));
        assert_eq!(accel_to_portal("Alt+Space").as_deref(), Some("ALT+space"));
        assert_eq!(accel_to_portal("F10").as_deref(), Some("F10"));
        assert_eq!(accel_to_portal("Hyper+Z"), None);
        assert_eq!(accel_to_portal(""), None);
        assert_eq!(accel_to_portal("Alt+F99"), None);
    }

    #[test]
    fn compares_triggers() {
        assert!(same_trigger("Alt+Z", "Alt+Z"));
        assert!(same_trigger("Z+Alt", "alt+z"));
        assert!(same_trigger("Meta+Shift+O", "Super+Shift+O"));
        assert!(!same_trigger("Alt+X", "Alt+Z"));
    }
}
