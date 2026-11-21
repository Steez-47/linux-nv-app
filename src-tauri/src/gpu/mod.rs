//! GPU telemetry and controls (NVML + nvidia-settings + privileged helper).
//! Owner: Claude-2 Opus. Replace the stubs; keep command names/signatures.

use crate::error::{AppError, AppResult};
use crate::models::{Control, GpuInfo, GpuTelemetry};
use serde_json::Value;
use tauri::AppHandle;

/// Called once from setup(): starts a background loop emitting EVENT_TELEMETRY
/// every `settings::get().telemetry_interval_ms`.
pub fn start_telemetry_loop(_app: AppHandle) {}

/// Called from setup() if `apply_gpu_on_start` is set.
pub fn apply_saved_controls() {}

#[tauri::command]
pub async fn gpu_list() -> AppResult<Vec<GpuInfo>> {
    Err(AppError::NotImplemented("gpu_list"))
}

#[tauri::command]
pub async fn gpu_telemetry(index: u32) -> AppResult<GpuTelemetry> {
    let _ = index;
    Err(AppError::NotImplemented("gpu_telemetry"))
}

#[tauri::command]
pub async fn gpu_controls(index: u32) -> AppResult<Vec<Control>> {
    let _ = index;
    Err(AppError::NotImplemented("gpu_controls"))
}

#[tauri::command]
pub async fn gpu_set_control(index: u32, id: String, value: Value) -> AppResult<Control> {
    let _ = (index, id, value);
    Err(AppError::NotImplemented("gpu_set_control"))
}

#[tauri::command]
pub async fn gpu_reset_controls(index: u32) -> AppResult<Vec<Control>> {
    let _ = index;
    Err(AppError::NotImplemented("gpu_reset_controls"))
}
