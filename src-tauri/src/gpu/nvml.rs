//! NVML access: lazy, process-wide init plus read helpers (GpuInfo, telemetry).

use crate::error::{AppError, AppResult};
use crate::models::{GpuInfo, GpuProcess, GpuTelemetry};
use nvml_wrapper::bitmasks::device::ThrottleReasons;
use nvml_wrapper::enum_wrappers::device::{Clock, TemperatureSensor};
use nvml_wrapper::enums::device::{DeviceArchitecture, UsedGpuMemory};
use nvml_wrapper::error::NvmlError;
use nvml_wrapper::{Device, Nvml};
use once_cell::sync::Lazy;
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

static NVML: Lazy<Result<Nvml, String>> = Lazy::new(init_nvml);

fn init_nvml() -> Result<Nvml, String> {
    match Nvml::init() {
        Ok(n) => Ok(n),
        Err(first) => {
            // Distros often ship only the versioned soname without -devel packages.
            match Nvml::builder().lib_path(std::ffi::OsStr::new("libnvidia-ml.so.1")).init() {
                Ok(n) => Ok(n),
                Err(_) => Err(describe_init_error(&first)),
            }
        }
    }
}

fn describe_init_error(e: &NvmlError) -> String {
    match e {
        NvmlError::LibloadingError(_) => "NVIDIA management library (libnvidia-ml.so.1) not found. \
             Install the proprietary NVIDIA driver (e.g. akmod-nvidia / nvidia-driver) and reboot."
            .into(),
        NvmlError::DriverNotLoaded => "The NVIDIA kernel driver is not loaded. Reboot, or check `lsmod | grep nvidia` \
             (Secure Boot may be blocking the module)."
            .into(),
        NvmlError::NoPermission => "No permission to access the NVIDIA device nodes (/dev/nvidia*).".into(),
        other => format!("Could not initialise NVML: {other}"),
    }
}

/// The shared NVML handle, or a user-facing error explaining why it's unavailable.
pub fn nvml() -> AppResult<&'static Nvml> {
    NVML.as_ref().map_err(|e| AppError::Unsupported(e.clone()))
}

pub fn device(index: u32) -> AppResult<Device<'static>> {
    let n = nvml()?;
    n.device_by_index(index).map_err(|e| match e {
        NvmlError::InvalidArg => AppError::NotFound(format!("No NVIDIA GPU with index {index}")),
        other => AppError::Other(format!("GPU {index}: {other}")),
    })
}

pub fn device_count() -> AppResult<u32> {
    nvml()?.device_count().map_err(|e| AppError::Other(format!("NVML device count: {e}")))
}

pub fn driver_version() -> Option<String> {
    nvml().ok()?.sys_driver_version().ok()
}

pub fn arch_name(a: &DeviceArchitecture) -> &'static str {
    match a {
        DeviceArchitecture::Kepler => "Kepler",
        DeviceArchitecture::Maxwell => "Maxwell",
        DeviceArchitecture::Pascal => "Pascal",
        DeviceArchitecture::Volta => "Volta",
        DeviceArchitecture::Turing => "Turing",
        DeviceArchitecture::Ampere => "Ampere",
        DeviceArchitecture::Ada => "Ada Lovelace",
        DeviceArchitecture::Hopper => "Hopper",
        DeviceArchitecture::Blackwell => "Blackwell",
        DeviceArchitecture::Unknown => "Unknown",
    }
}

fn mw_to_w(mw: u32) -> f64 {
    (mw as f64 / 1000.0 * 10.0).round() / 10.0
}

pub fn gpu_info(index: u32) -> AppResult<GpuInfo> {
    let n = nvml()?;
    let d = device(index)?;
    let cuda_version = n.sys_cuda_driver_version().ok().map(|v| {
        // e.g. 13040 -> "13.4"
        format!("{}.{}", v / 1000, (v % 1000) / 10)
    });
    let constraints = d.power_management_limit_constraints().ok();
    Ok(GpuInfo {
        index,
        name: d.name().unwrap_or_else(|_| "NVIDIA GPU".into()),
        uuid: d.uuid().unwrap_or_default(),
        pci_bus_id: d.pci_info().map(|p| p.bus_id).unwrap_or_default(),
        driver_version: n.sys_driver_version().unwrap_or_default(),
        cuda_version,
        vbios_version: d.vbios_version().ok(),
        architecture: d.architecture().ok().map(|a| arch_name(&a).to_string()),
        memory_total_mb: d.memory_info().map(|m| m.total / 1024 / 1024).unwrap_or(0),
        pcie_gen_max: d.max_pcie_link_gen().ok(),
        pcie_width_max: d.max_pcie_link_width().ok(),
        power_limit_default_w: d.power_management_limit_default().ok().map(mw_to_w),
        power_limit_min_w: constraints.as_ref().map(|c| mw_to_w(c.min_limit)),
        power_limit_max_w: constraints.as_ref().map(|c| mw_to_w(c.max_limit)),
        fan_count: d.num_fans().unwrap_or(0),
    })
}

pub fn gpu_list() -> AppResult<Vec<GpuInfo>> {
    (0..device_count()?).map(gpu_info).collect()
}

/// Map NVML clock-event ("throttle") reasons to short human-readable strings.
pub fn throttle_reason_strings(r: ThrottleReasons) -> Vec<String> {
    let table: [(ThrottleReasons, &str); 9] = [
        (ThrottleReasons::GPU_IDLE, "Idle"),
        (ThrottleReasons::APPLICATIONS_CLOCKS_SETTING, "Clock limit (user setting)"),
        (ThrottleReasons::SW_POWER_CAP, "Power cap"),
        (ThrottleReasons::HW_SLOWDOWN, "Hardware slowdown"),
        (ThrottleReasons::SYNC_BOOST, "Sync boost"),
        (ThrottleReasons::SW_THERMAL_SLOWDOWN, "Thermal (software)"),
        (ThrottleReasons::HW_THERMAL_SLOWDOWN, "Thermal (hardware)"),
        (ThrottleReasons::HW_POWER_BRAKE_SLOWDOWN, "Power brake"),
        (ThrottleReasons::DISPLAY_CLOCK_SETTING, "Display clock"),
    ];
    table.iter().filter(|(f, _)| r.contains(*f)).map(|(_, s)| s.to_string()).collect()
}

pub fn process_name(pid: u32) -> String {
    std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("pid {pid}"))
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn telemetry(index: u32) -> AppResult<GpuTelemetry> {
    let d = device(index)?;
    let util = d.utilization_rates().ok();
    let mem = d.memory_info().ok();
    let fans = d.num_fans().unwrap_or(0);

    // Graphics + compute processes, de-duplicated by pid.
    let mut procs: BTreeMap<u32, Option<u64>> = BTreeMap::new();
    for list in [d.running_graphics_processes(), d.running_compute_processes()].into_iter().flatten() {
        for p in list {
            let used = match p.used_gpu_memory {
                UsedGpuMemory::Used(b) => Some(b / 1024 / 1024),
                UsedGpuMemory::Unavailable => None,
            };
            let e = procs.entry(p.pid).or_insert(None);
            *e = match (*e, used) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (a, b) => a.or(b),
            };
        }
    }

    Ok(GpuTelemetry {
        index,
        timestamp_ms: now_ms(),
        temperature_c: d.temperature(TemperatureSensor::Gpu).ok(),
        gpu_util_pct: util.as_ref().map(|u| u.gpu),
        mem_util_pct: util.as_ref().map(|u| u.memory),
        encoder_util_pct: d.encoder_utilization().ok().map(|u| u.utilization),
        decoder_util_pct: d.decoder_utilization().ok().map(|u| u.utilization),
        memory_used_mb: mem.as_ref().map(|m| m.used / 1024 / 1024),
        memory_total_mb: mem.as_ref().map(|m| m.total / 1024 / 1024),
        power_draw_w: d.power_usage().ok().map(mw_to_w),
        power_limit_w: d.enforced_power_limit().ok().map(mw_to_w),
        clock_graphics_mhz: d.clock_info(Clock::Graphics).ok(),
        clock_memory_mhz: d.clock_info(Clock::Memory).ok(),
        clock_sm_mhz: d.clock_info(Clock::SM).ok(),
        clock_video_mhz: d.clock_info(Clock::Video).ok(),
        fan_speed_pct: (0..fans).filter_map(|i| d.fan_speed(i).ok()).collect(),
        pstate: d.performance_state().ok().and_then(|p| pstate_name(p.as_c())),
        pcie_gen_current: d.current_pcie_link_gen().ok(),
        pcie_width_current: d.current_pcie_link_width().ok(),
        throttle_reasons: d.current_throttle_reasons().map(throttle_reason_strings).unwrap_or_default(),
        processes: procs
            .into_iter()
            .map(|(pid, used_memory_mb)| GpuProcess { pid, name: process_name(pid), used_memory_mb })
            .collect(),
    })
}

fn pstate_name(c: u32) -> Option<String> {
    // NVML_PSTATE_0..15 = 0..15, UNKNOWN = 32
    (c <= 15).then(|| format!("P{c}"))
}

pub fn telemetry_all() -> AppResult<Vec<GpuTelemetry>> {
    (0..device_count()?).map(telemetry).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn throttle_strings() {
        let r = ThrottleReasons::SW_POWER_CAP | ThrottleReasons::HW_THERMAL_SLOWDOWN;
        assert_eq!(throttle_reason_strings(r), vec!["Power cap", "Thermal (hardware)"]);
        assert!(throttle_reason_strings(ThrottleReasons::NONE).is_empty());
    }

    #[test]
    fn pstates() {
        assert_eq!(pstate_name(0).as_deref(), Some("P0"));
        assert_eq!(pstate_name(32), None);
    }
}
