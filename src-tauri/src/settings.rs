//! App preferences store (settings.json). Owner: integrator.

use crate::error::AppResult;
use crate::models::{AppSettings, EVENT_SETTINGS_CHANGED};
use parking_lot::RwLock;
use tauri::{AppHandle, Emitter};

static SETTINGS: once_cell::sync::Lazy<RwLock<AppSettings>> =
    once_cell::sync::Lazy::new(|| RwLock::new(load_from_disk()));

fn load_from_disk() -> AppSettings {
    std::fs::read_to_string(crate::paths::settings_file())
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .map(|v| {
            // Merge over defaults so new fields get sane values.
            let mut base = serde_json::to_value(AppSettings::default()).unwrap();
            if let (Some(b), Some(o)) = (base.as_object_mut(), v.as_object()) {
                for (k, val) in o {
                    b.insert(k.clone(), val.clone());
                }
            }
            serde_json::from_value(base).unwrap_or_default()
        })
        .unwrap_or_default()
}

/// Current settings snapshot (cheap clone).
pub fn get() -> AppSettings {
    SETTINGS.read().clone()
}

pub fn save(new: AppSettings) -> AppResult<()> {
    crate::paths::ensure_dirs()?;
    let tmp = crate::paths::settings_file().with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&new)?)?;
    std::fs::rename(&tmp, crate::paths::settings_file())?;
    *SETTINGS.write() = new;
    Ok(())
}

#[tauri::command]
pub fn app_settings_get() -> AppSettings {
    get()
}

#[tauri::command]
pub fn app_settings_set(app: AppHandle, settings: AppSettings) -> AppResult<AppSettings> {
    let old = get();
    save(settings.clone())?;
    let _ = app.emit(EVENT_SETTINGS_CHANGED, &settings);
    if old.overlay_hotkey != settings.overlay_hotkey {
        crate::overlay::on_hotkey_changed(&app, &settings.overlay_hotkey);
    }
    Ok(settings)
}
