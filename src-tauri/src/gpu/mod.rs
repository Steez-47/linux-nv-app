//! GPU telemetry and controls (NVML + nvidia-settings + privileged helper).
//! Owner: Claude-2 Opus.
//!
//! * `nvml`        – lazy NVML handle, GpuInfo + telemetry readers
//! * `controls`    – `Control` descriptors and value → operation planning
//! * `ops`         – root operations shared with `bin/nv-control-helper.rs`
//! * `privileged`  – `pkexec nv-control-helper …` invocation
//! * `nvsettings`  – nvidia-settings (X11-only) access
//! * `state`       – `<data>/gpu-state.json` (last applied values)

pub mod controls;
pub mod nvml;
pub mod nvsettings;
pub mod ops;
pub mod privileged;
pub mod state;

use crate::error::{AppError, AppResult};
use crate::models::{Control, EVENT_TELEMETRY, GpuInfo, GpuTelemetry};
use controls::Plan;
use serde_json::Value;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

/// Called once from setup(): starts a background loop emitting EVENT_TELEMETRY
/// every `settings::get().telemetry_interval_ms` (re-read each tick).
pub fn start_telemetry_loop(app: AppHandle) {
    let spawned = std::thread::Builder::new().name("nv-telemetry".into()).spawn(move || {
        let mut warned = false;
        loop {
            let interval = crate::settings::get().telemetry_interval_ms.clamp(100, 60_000);
            match nvml::telemetry_all() {
                Ok(t) => {
                    warned = false;
                    if let Err(e) = app.emit(EVENT_TELEMETRY, &t) {
                        log::debug!("telemetry emit failed: {e}");
                    }
                    std::thread::sleep(Duration::from_millis(interval));
                }
                Err(e) => {
                    if !warned {
                        log::warn!("GPU telemetry unavailable: {e}");
                        warned = true;
                    }
                    std::thread::sleep(Duration::from_millis(interval.max(5_000)));
                }
            }
        }
    });
    if let Err(e) = spawned {
        log::error!("could not start telemetry thread: {e}");
    }
}

/// Called from setup() if `apply_gpu_on_start` is set. Runs in the background
/// (it may show a polkit prompt) and uses a single pkexec invocation for all GPUs.
pub fn apply_saved_controls() {
    let _ = std::thread::Builder::new().name("nv-gpu-apply".into()).spawn(|| {
        if let Err(e) = apply_saved_blocking() {
            log::warn!("re-applying saved GPU settings failed: {e}");
        }
    });
}

fn apply_saved_blocking() -> AppResult<()> {
    let mut st = state::load();
    if st.gpus.is_empty() {
        return Ok(());
    }
    let mut ops = Vec::new();
    let mut nvs = Vec::new();
    let mut applied = Vec::new();
    for index in 0..nvml::device_count()? {
        let uuid = nvml::device(index)?.uuid().unwrap_or_default();
        let Some(saved) = st.gpu(&uuid) else { continue };
        let ctls = controls::build(index, &st)?;
        let plan = controls::plan_saved(index, &ctls, &saved.values);
        ops.extend(plan.ops.into_iter().map(|o| (index, o)));
        nvs.extend(plan.nvsettings);
        applied.push(uuid);
    }
    privileged::apply_batch(&ops)?;
    for (attr, v) in nvs {
        if let Err(e) = nvsettings::assign(&attr, v) {
            log::warn!("{e}");
        }
    }
    for uuid in applied {
        st.mark_applied(&uuid);
    }
    state::save(&st)?;
    log::info!("re-applied {} saved GPU operation(s)", ops.len());
    Ok(())
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> AppResult<T> + Send + 'static) -> AppResult<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| AppError::Other(format!("task failed: {e}")))?
}

/// Execute a plan (helper + nvidia-settings) and persist recorded values.
fn execute(index: u32, plan: Plan) -> AppResult<()> {
    let ops: Vec<_> = plan.ops.iter().map(|o| (index, *o)).collect();
    privileged::apply_batch(&ops)?;
    for (attr, v) in &plan.nvsettings {
        nvsettings::assign(attr, *v)?;
    }
    let uuid = nvml::device(index)?.uuid().unwrap_or_default();
    let mut st = state::load();
    for (id, value, default) in &plan.record {
        st.record(&uuid, index, id, value, default);
    }
    state::save(&st)
}

#[tauri::command]
pub async fn gpu_list() -> AppResult<Vec<GpuInfo>> {
    blocking(nvml::gpu_list).await
}

#[tauri::command]
pub async fn gpu_telemetry(index: u32) -> AppResult<GpuTelemetry> {
    blocking(move || nvml::telemetry(index)).await
}

#[tauri::command]
pub async fn gpu_controls(index: u32) -> AppResult<Vec<Control>> {
    blocking(move || controls::build(index, &state::load())).await
}

#[tauri::command]
pub async fn gpu_set_control(index: u32, id: String, value: Value) -> AppResult<Control> {
    blocking(move || {
        let ctls = controls::build(index, &state::load())?;
        let plan = controls::plan(index, &ctls, &id, &value)?;
        execute(index, plan)?;
        let after = controls::build(index, &state::load())?;
        let mut c = after
            .into_iter()
            .find(|c| c.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Unknown GPU control {id}")))?;
        // Write-only / dry-run paths can't be read back; show what was applied.
        if privileged::dry_run() || matches!(id.as_str(), controls::LOCKED_CLOCKS | controls::MEM_LOCKED_CLOCKS) {
            c.value = value;
        }
        Ok(c)
    })
    .await
}

#[tauri::command]
pub async fn gpu_reset_controls(index: u32) -> AppResult<Vec<Control>> {
    blocking(move || {
        let st = state::load();
        let ctls = controls::build(index, &st)?;
        let uuid = nvml::device(index)?.uuid().unwrap_or_default();
        let plan = controls::plan_reset(index, &ctls, st.gpu(&uuid).map(|g| &g.values));
        let ops: Vec<_> = plan.ops.iter().map(|o| (index, *o)).collect();
        privileged::apply_batch(&ops)?;
        for (attr, v) in &plan.nvsettings {
            nvsettings::assign(attr, *v)?;
        }
        let mut st = state::load();
        st.gpus.remove(&uuid);
        state::save(&st)?;
        controls::build(index, &st)
    })
    .await
}

#[cfg(test)]
mod live {
    //! Live read checks against the real GPU: `cargo test -- --ignored live --nocapture`.
    use super::*;

    #[test]
    #[ignore = "needs a real NVIDIA GPU"]
    fn live_read_paths() {
        let gpus = nvml::gpu_list().expect("gpu_list");
        println!("gpu_list = {}", serde_json::to_string_pretty(&gpus).unwrap());
        let t = nvml::telemetry_all().expect("telemetry");
        println!("telemetry = {}", serde_json::to_string_pretty(&t).unwrap());
        let ctls = controls::build(0, &state::GpuState::default()).expect("controls");
        for c in &ctls {
            println!(
                "{:<22} value={:<10} default={:<10} kind={} available={} priv={} {}",
                c.id,
                c.value.to_string(),
                c.default.to_string(),
                serde_json::to_string(&c.kind).unwrap(),
                c.available,
                c.requires_privilege,
                c.unavailable_reason.clone().unwrap_or_default()
            );
        }
    }

    /// End-to-end write path through the real helper in `--dry-run` mode:
    /// validates against the device, writes nothing.
    #[test]
    #[ignore = "needs a real NVIDIA GPU and a built nv-control-helper"]
    fn live_dry_run_set_and_reset() {
        let home = tempfile::tempdir().unwrap();
        // SAFETY: test-only, single test touches these vars.
        unsafe {
            std::env::set_var("NV_CONTROL_HOME", home.path());
            std::env::set_var("NV_CONTROL_GPU_DRY_RUN", "1");
        }
        let st = state::load();
        let ctls = controls::build(0, &st).unwrap();
        let pl = ctls.iter().find(|c| c.id == controls::POWER_LIMIT).unwrap();
        let (min, _) = match pl.kind {
            crate::models::ControlKind::Slider { min, max, .. } => (min, max),
            _ => unreachable!(),
        };
        let target = serde_json::json!(min as u32 + 10);
        let plan = controls::plan(0, &ctls, controls::POWER_LIMIT, &target).unwrap();
        println!("plan = {plan:?}");
        execute(0, plan).unwrap();
        let saved = state::load();
        println!("state = {}", serde_json::to_string(&saved).unwrap());
        assert_eq!(saved.gpus.values().next().unwrap().values[controls::POWER_LIMIT], target);

        // Out-of-range rejected before any prompt.
        assert!(controls::plan(0, &ctls, controls::POWER_LIMIT, &serde_json::json!(5000)).is_err());
        assert!(controls::plan(0, &ctls, controls::CLOCK_OFFSET, &serde_json::json!(99999)).is_err());

        // Batch through apply-state (fan manual = 2 ops).
        let p = controls::plan(0, &ctls, controls::FAN_MODE, &serde_json::json!("manual")).unwrap();
        println!("fan plan = {p:?}");
        execute(0, p).unwrap();

        let st = state::load();
        let uuid = st.gpus.keys().next().unwrap().clone();
        let reset = controls::plan_reset(0, &ctls, st.gpu(&uuid).map(|g| &g.values));
        println!("reset plan = {reset:?}");
        let ops: Vec<_> = reset.ops.iter().map(|o| (0, *o)).collect();
        println!("{}", privileged::apply_batch(&ops).unwrap());
    }
}
