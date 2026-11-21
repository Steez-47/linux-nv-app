//! Persisted "last applied" GPU control values: `<data>/gpu-state.json`.
//!
//! Keyed by GPU UUID (indices can change between boots). Values that equal the
//! control's default are not stored, so `apply_saved_controls` only replays
//! real changes and `gpu_reset_controls` only touches what the user changed.

use crate::error::AppResult;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuSaved {
    /// Last known NVML index (informational).
    pub index: u32,
    /// `/proc/sys/kernel/random/boot_id` at the time values were last applied.
    /// NVML settings don't survive a reboot/driver reload; this tells us
    /// whether write-only values (locked clocks) are still in effect.
    #[serde(default)]
    pub boot_id: Option<String>,
    /// control id -> value
    #[serde(default)]
    pub values: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuState {
    pub version: u32,
    #[serde(default)]
    pub gpus: BTreeMap<String, GpuSaved>,
}

impl Default for GpuState {
    fn default() -> Self {
        Self { version: 1, gpus: BTreeMap::new() }
    }
}

pub fn state_file() -> PathBuf {
    crate::paths::data_dir().join("gpu-state.json")
}

pub fn current_boot_id() -> Option<String> {
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok().map(|s| s.trim().to_string())
}

pub fn load() -> GpuState {
    std::fs::read_to_string(state_file())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(state: &GpuState) -> AppResult<()> {
    let path = state_file();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(state)?)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

impl GpuState {
    pub fn gpu(&self, uuid: &str) -> Option<&GpuSaved> {
        self.gpus.get(uuid)
    }

    /// Record a value (or remove it when it equals the default).
    pub fn record(&mut self, uuid: &str, index: u32, id: &str, value: &Value, default: &Value) {
        let g = self.gpus.entry(uuid.to_string()).or_default();
        g.index = index;
        g.boot_id = current_boot_id();
        if value == default || value.is_null() {
            g.values.remove(id);
        } else {
            g.values.insert(id.to_string(), value.clone());
        }
        if g.values.is_empty() {
            self.gpus.remove(uuid);
        }
    }

    /// Saved value for a control, only if it was applied during this boot.
    pub fn live_value(&self, uuid: &str, id: &str) -> Option<&Value> {
        let g = self.gpus.get(uuid)?;
        if g.boot_id.is_some() && g.boot_id == current_boot_id() { g.values.get(id) } else { None }
    }

    pub fn mark_applied(&mut self, uuid: &str) {
        if let Some(g) = self.gpus.get_mut(uuid) {
            g.boot_id = current_boot_id();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn record_drops_defaults() {
        let mut s = GpuState::default();
        s.record("GPU-1", 0, "gpu.powerLimit", &json!(200), &json!(245));
        s.record("GPU-1", 0, "gpu.clockOffset", &json!(0), &json!(0));
        assert_eq!(s.gpu("GPU-1").unwrap().values.len(), 1);
        assert_eq!(s.live_value("GPU-1", "gpu.powerLimit"), Some(&json!(200)));
        s.record("GPU-1", 0, "gpu.powerLimit", &json!(245), &json!(245));
        assert!(s.gpu("GPU-1").is_none());
    }

    #[test]
    fn stale_boot_is_not_live() {
        let mut s = GpuState::default();
        s.record("GPU-1", 0, "gpu.lockedClocks", &json!(2500), &json!(0));
        s.gpus.get_mut("GPU-1").unwrap().boot_id = Some("old-boot".into());
        assert_eq!(s.live_value("GPU-1", "gpu.lockedClocks"), None);
        s.mark_applied("GPU-1");
        assert_eq!(s.live_value("GPU-1", "gpu.lockedClocks"), Some(&json!(2500)));
    }

    #[test]
    fn roundtrip_file() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("gpu-state.json");
        let mut s = GpuState::default();
        s.record("GPU-x", 0, "gpu.fanMode", &json!("manual"), &json!("auto"));
        std::fs::write(&p, serde_json::to_vec(&s).unwrap()).unwrap();
        let back: GpuState = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        assert_eq!(back, s);
    }
}
