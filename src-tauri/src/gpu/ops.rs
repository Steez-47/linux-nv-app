//! Privileged GPU operations, shared verbatim between the app and the root
//! helper (`src/bin/nv-control-helper.rs` includes this file via `#[path]`).
//!
//! Keep this file dependency-light: std + serde + nvml_wrapper only, so the
//! helper binary does not link the GUI stack.
//!
//! Every op is parsed from strings (exactly what arrives on the helper's argv or
//! in a batch file), validated against live NVML constraints, then applied.

use nvml_wrapper::Device;
use nvml_wrapper::enum_wrappers::device::{Clock, PerformanceState};
use nvml_wrapper::enums::device::{FanControlPolicy, GpuLockedClocksSetting, PowerMizerMode};
use nvml_wrapper::error::NvmlError;
use serde::{Deserialize, Serialize};

/// Upper bound on ops per batch file.
pub const MAX_BATCH_OPS: usize = 64;
/// Upper bound on batch file size (bytes).
pub const MAX_BATCH_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MizerMode {
    Adaptive,
    Max,
    Auto,
    Consistent,
}

impl MizerMode {
    pub fn as_str(self) -> &'static str {
        match self {
            MizerMode::Adaptive => "adaptive",
            MizerMode::Max => "max",
            MizerMode::Auto => "auto",
            MizerMode::Consistent => "consistent",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "adaptive" => MizerMode::Adaptive,
            "max" => MizerMode::Max,
            "auto" => MizerMode::Auto,
            "consistent" => MizerMode::Consistent,
            _ => return None,
        })
    }
    pub fn to_nvml(self) -> PowerMizerMode {
        match self {
            MizerMode::Adaptive => PowerMizerMode::Adaptive,
            MizerMode::Max => PowerMizerMode::PreferMaximumPerformance,
            MizerMode::Auto => PowerMizerMode::Auto,
            MizerMode::Consistent => PowerMizerMode::PreferConsistentPerformance,
        }
    }
    pub fn from_nvml(m: PowerMizerMode) -> Self {
        match m {
            PowerMizerMode::Adaptive => MizerMode::Adaptive,
            PowerMizerMode::PreferMaximumPerformance => MizerMode::Max,
            PowerMizerMode::Auto => MizerMode::Auto,
            PowerMizerMode::PreferConsistentPerformance => MizerMode::Consistent,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// Watts.
    PowerLimit(u32),
    /// MHz, graphics clock offset (P0).
    ClockOffset(i32),
    /// MHz, memory clock offset (P0).
    MemOffset(i32),
    /// Max graphics clock lock in MHz; 0 = reset/unlock.
    LockedClocks(u32),
    /// Memory clock lock in MHz; 0 = reset/unlock.
    MemLockedClocks(u32),
    Persistence(bool),
    PowerMizer(MizerMode),
    /// true = manual, false = automatic (driver curve).
    FanManual(bool),
    /// Percent, applied to every fan.
    FanSpeed(u32),
}

/// One entry of a batch (`apply-state`) file.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BatchEntry {
    pub gpu: u32,
    pub op: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BatchFile {
    pub version: u32,
    pub ops: Vec<BatchEntry>,
}

fn parse_u32(v: &str) -> Result<u32, String> {
    if v.is_empty() || v.len() > 10 || !v.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("expected a non-negative integer, got {v:?}"));
    }
    v.parse::<u32>().map_err(|_| format!("integer out of range: {v:?}"))
}

fn parse_i32(v: &str) -> Result<i32, String> {
    let digits = v.strip_prefix('-').unwrap_or(v);
    if digits.is_empty() || digits.len() > 9 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("expected an integer, got {v:?}"));
    }
    v.parse::<i32>().map_err(|_| format!("integer out of range: {v:?}"))
}

fn parse_bool01(v: &str) -> Result<bool, String> {
    match v {
        "1" => Ok(true),
        "0" => Ok(false),
        _ => Err(format!("expected 0 or 1, got {v:?}")),
    }
}

/// Parse a gpu index argument.
pub fn parse_gpu(v: &str) -> Result<u32, String> {
    let n = parse_u32(v)?;
    if n > 63 {
        return Err(format!("GPU index {n} out of range"));
    }
    Ok(n)
}

impl Op {
    /// Whitelisted op names.
    pub const NAMES: [&'static str; 9] = [
        "power-limit",
        "clock-offset",
        "mem-offset",
        "locked-clocks",
        "mem-locked-clocks",
        "persistence",
        "power-mizer",
        "fan-policy",
        "fan-speed",
    ];

    pub fn parse(op: &str, value: &str) -> Result<Op, String> {
        Ok(match op {
            "power-limit" => Op::PowerLimit(parse_u32(value)?),
            "clock-offset" => Op::ClockOffset(parse_i32(value)?),
            "mem-offset" => Op::MemOffset(parse_i32(value)?),
            "locked-clocks" => Op::LockedClocks(parse_u32(value)?),
            "mem-locked-clocks" => Op::MemLockedClocks(parse_u32(value)?),
            "persistence" => Op::Persistence(parse_bool01(value)?),
            "power-mizer" => Op::PowerMizer(
                MizerMode::parse(value).ok_or_else(|| format!("unknown PowerMizer mode {value:?}"))?,
            ),
            "fan-policy" => Op::FanManual(match value {
                "manual" => true,
                "auto" => false,
                _ => return Err(format!("expected auto|manual, got {value:?}")),
            }),
            "fan-speed" => Op::FanSpeed(parse_u32(value)?),
            _ => return Err(format!("unknown operation {op:?}")),
        })
    }

    pub fn name(&self) -> &'static str {
        match self {
            Op::PowerLimit(_) => "power-limit",
            Op::ClockOffset(_) => "clock-offset",
            Op::MemOffset(_) => "mem-offset",
            Op::LockedClocks(_) => "locked-clocks",
            Op::MemLockedClocks(_) => "mem-locked-clocks",
            Op::Persistence(_) => "persistence",
            Op::PowerMizer(_) => "power-mizer",
            Op::FanManual(_) => "fan-policy",
            Op::FanSpeed(_) => "fan-speed",
        }
    }

    pub fn value_string(&self) -> String {
        match *self {
            Op::PowerLimit(v) | Op::LockedClocks(v) | Op::MemLockedClocks(v) | Op::FanSpeed(v) => v.to_string(),
            Op::ClockOffset(v) | Op::MemOffset(v) => v.to_string(),
            Op::Persistence(b) => if b { "1" } else { "0" }.into(),
            Op::PowerMizer(m) => m.as_str().into(),
            Op::FanManual(m) => if m { "manual" } else { "auto" }.into(),
        }
    }

    pub fn to_entry(self, gpu: u32) -> BatchEntry {
        BatchEntry { gpu, op: self.name().into(), value: self.value_string() }
    }

    /// Check the value against what the device reports it supports.
    pub fn validate(&self, d: &Device) -> Result<(), String> {
        let nv = |e: NvmlError| format!("{}: cannot read device limits: {e}", self.name());
        match *self {
            Op::PowerLimit(w) => {
                let c = d.power_management_limit_constraints().map_err(nv)?;
                let mw = w.checked_mul(1000).ok_or("power limit overflow")?;
                if mw < c.min_limit || mw > c.max_limit {
                    return Err(format!(
                        "power limit {w} W outside supported range {}–{} W",
                        c.min_limit / 1000,
                        c.max_limit / 1000
                    ));
                }
            }
            Op::ClockOffset(v) | Op::MemOffset(v) => {
                let clock = if matches!(self, Op::ClockOffset(_)) { Clock::Graphics } else { Clock::Memory };
                let (min, max) = offset_range(d, clock).map_err(nv)?;
                if v < min || v > max {
                    return Err(format!("{} {v} MHz outside supported range {min}…{max} MHz", self.name()));
                }
            }
            Op::LockedClocks(v) => {
                if v != 0 {
                    let (min, max) = graphics_clock_range(d).map_err(nv)?;
                    if v < min || v > max {
                        return Err(format!("locked clock {v} MHz outside supported range {min}–{max} MHz"));
                    }
                }
            }
            Op::MemLockedClocks(v) => {
                if v != 0 {
                    let clocks = d.supported_memory_clocks().map_err(nv)?;
                    if !clocks.contains(&v) {
                        return Err(format!("memory clock {v} MHz is not one of the supported clocks {clocks:?}"));
                    }
                }
            }
            Op::Persistence(_) => {
                d.is_in_persistent_mode().map_err(nv)?;
            }
            Op::PowerMizer(m) => {
                let info = d.power_mizer_mode().map_err(nv)?;
                if !mizer_supported(info.supported.bits(), m) {
                    return Err(format!("PowerMizer mode {} is not supported by this GPU", m.as_str()));
                }
            }
            Op::FanManual(_) => {
                let n = d.num_fans().map_err(nv)?;
                if n == 0 {
                    return Err("this GPU has no controllable fans".into());
                }
            }
            Op::FanSpeed(p) => {
                let (min, max) = d.min_max_fan_speed().map_err(nv)?;
                if p < min || p > max {
                    return Err(format!("fan speed {p}% outside supported range {min}–{max}%"));
                }
            }
        }
        Ok(())
    }

    /// Perform the NVML write. Requires root for every op here.
    pub fn apply(&self, d: &mut Device) -> Result<(), String> {
        let e = |err: NvmlError| match err {
            NvmlError::NoPermission => format!("{}: permission denied (must run as root)", self.name()),
            NvmlError::NotSupported => format!("{}: not supported by this GPU/driver", self.name()),
            other => format!("{}: {other}", self.name()),
        };
        match *self {
            Op::PowerLimit(w) => d.set_power_management_limit(w * 1000).map_err(e),
            Op::ClockOffset(v) => set_offset(d, Clock::Graphics, v).map_err(e),
            Op::MemOffset(v) => set_offset(d, Clock::Memory, v).map_err(e),
            Op::LockedClocks(0) => d.reset_gpu_locked_clocks().map_err(e),
            Op::LockedClocks(v) => {
                let (min, _) = graphics_clock_range(d).map_err(e)?;
                d.set_gpu_locked_clocks(GpuLockedClocksSetting::Numeric { min_clock_mhz: min, max_clock_mhz: v })
                    .map_err(e)
            }
            Op::MemLockedClocks(0) => d.reset_mem_locked_clocks().map_err(e),
            Op::MemLockedClocks(v) => d.set_mem_locked_clocks(v, v).map_err(e),
            Op::Persistence(b) => d.set_persistent(b).map_err(e),
            Op::PowerMizer(m) => d.set_power_mizer_mode(m.to_nvml()).map_err(e),
            Op::FanManual(manual) => {
                let n = d.num_fans().map_err(e)?;
                for i in 0..n {
                    if manual {
                        d.set_fan_control_policy(i, FanControlPolicy::Manual).map_err(e)?;
                    } else {
                        d.set_default_fan_speed(i).map_err(e)?;
                    }
                }
                Ok(())
            }
            Op::FanSpeed(p) => {
                let n = d.num_fans().map_err(e)?;
                for i in 0..n {
                    d.set_fan_speed(i, p).map_err(e)?;
                }
                Ok(())
            }
        }
    }
}

pub fn mizer_supported(bits: u32, m: MizerMode) -> bool {
    use nvml_wrapper::bitmasks::device::PowerMizerModes as M;
    let flag = match m {
        MizerMode::Adaptive => M::ADAPTIVE,
        MizerMode::Max => M::PREFER_MAXIMUM_PERFORMANCE,
        MizerMode::Auto => M::AUTO,
        MizerMode::Consistent => M::PREFER_CONSISTENT_PERFORMANCE,
    };
    M::from_bits_truncate(bits).contains(flag)
}

/// (min, max) offset in MHz for the P0 state. Falls back to a conservative
/// range if only the legacy VF-offset API is available.
pub fn offset_range(d: &Device, clock: Clock) -> Result<(i32, i32), NvmlError> {
    match d.clock_offset(clock, PerformanceState::Zero) {
        Ok(o) => Ok((o.min_clock_offset_mhz, o.max_clock_offset_mhz)),
        Err(NvmlError::NotSupported | NvmlError::FailedToLoadSymbol(_)) => {
            // Legacy API: no range reported; probe that it exists at all.
            if clock == Clock::Graphics { d.gpc_clock_vf_offset()? } else { d.mem_clock_vf_offset()? };
            Ok(if clock == Clock::Graphics { (-500, 500) } else { (-1000, 1000) })
        }
        Err(e) => Err(e),
    }
}

/// Current offset in MHz.
pub fn current_offset(d: &Device, clock: Clock) -> Result<i32, NvmlError> {
    match d.clock_offset(clock, PerformanceState::Zero) {
        Ok(o) => Ok(o.clock_offset_mhz),
        Err(NvmlError::NotSupported | NvmlError::FailedToLoadSymbol(_)) => {
            if clock == Clock::Graphics { d.gpc_clock_vf_offset() } else { d.mem_clock_vf_offset() }
        }
        Err(e) => Err(e),
    }
}

fn set_offset(d: &mut Device, clock: Clock, v: i32) -> Result<(), NvmlError> {
    match d.set_clock_offset(clock, PerformanceState::Zero, v) {
        Err(NvmlError::NotSupported | NvmlError::FailedToLoadSymbol(_)) => {
            if clock == Clock::Graphics { d.set_gpc_clock_vf_offset(v) } else { d.set_mem_clock_vf_offset(v) }
        }
        r => r,
    }
}

/// (lowest, highest) graphics clock in MHz across supported P-states.
pub fn graphics_clock_range(d: &Device) -> Result<(u32, u32), NvmlError> {
    let max = d.max_clock_info(Clock::Graphics)?;
    let min = d
        .supported_performance_states()
        .ok()
        .and_then(|ps| ps.into_iter().filter_map(|p| d.min_max_clock_of_pstate(Clock::Graphics, p).ok()).map(|(lo, _)| lo).min())
        .unwrap_or(0);
    Ok((min.min(max), max))
}

/// Parse and sanity-check a batch file's JSON body (no NVML access).
pub fn parse_batch(json: &str) -> Result<Vec<(u32, Op)>, String> {
    let f: BatchFile = serde_json::from_str(json).map_err(|e| format!("invalid batch file: {e}"))?;
    if f.version != 1 {
        return Err(format!("unsupported batch file version {}", f.version));
    }
    if f.ops.len() > MAX_BATCH_OPS {
        return Err(format!("too many operations ({} > {MAX_BATCH_OPS})", f.ops.len()));
    }
    f.ops
        .iter()
        .map(|e| {
            if e.gpu > 63 {
                return Err(format!("GPU index {} out of range", e.gpu));
            }
            Op::parse(&e.op, &e.value).map(|op| (e.gpu, op))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_whitelisted_ops() {
        assert_eq!(Op::parse("power-limit", "220"), Ok(Op::PowerLimit(220)));
        assert_eq!(Op::parse("clock-offset", "-150"), Ok(Op::ClockOffset(-150)));
        assert_eq!(Op::parse("mem-offset", "1000"), Ok(Op::MemOffset(1000)));
        assert_eq!(Op::parse("persistence", "1"), Ok(Op::Persistence(true)));
        assert_eq!(Op::parse("power-mizer", "max"), Ok(Op::PowerMizer(MizerMode::Max)));
        assert_eq!(Op::parse("fan-policy", "auto"), Ok(Op::FanManual(false)));
        assert_eq!(Op::parse("fan-speed", "55"), Ok(Op::FanSpeed(55)));
        for n in Op::NAMES {
            assert!(Op::parse(n, "x").is_err(), "{n}");
        }
    }

    #[test]
    fn rejects_malformed_values() {
        for bad in ["", "+5", " 5", "5 ", "1e3", "0x10", "99999999999", "5.0", "--5", "-"] {
            assert!(Op::parse("power-limit", bad).is_err(), "{bad:?}");
            assert!(Op::parse("clock-offset", bad).is_err(), "{bad:?}");
        }
        assert!(Op::parse("power-limit", "-5").is_err());
        assert!(Op::parse("persistence", "true").is_err());
        assert!(Op::parse("rm -rf", "1").is_err());
        assert!(Op::parse("fan-policy", "MANUAL").is_err());
        assert!(parse_gpu("64").is_err());
        assert!(parse_gpu("-1").is_err());
        assert_eq!(parse_gpu("0"), Ok(0));
    }

    #[test]
    fn roundtrips_through_entries() {
        let ops = [
            Op::PowerLimit(200),
            Op::ClockOffset(-30),
            Op::MemOffset(500),
            Op::LockedClocks(0),
            Op::MemLockedClocks(10501),
            Op::Persistence(false),
            Op::PowerMizer(MizerMode::Adaptive),
            Op::FanManual(true),
            Op::FanSpeed(40),
        ];
        let file = BatchFile { version: 1, ops: ops.iter().map(|o| o.to_entry(0)).collect() };
        let parsed = parse_batch(&serde_json::to_string(&file).unwrap()).unwrap();
        assert_eq!(parsed.into_iter().map(|(_, o)| o).collect::<Vec<_>>(), ops);
    }

    #[test]
    fn batch_validation() {
        assert!(parse_batch(r#"{"version":2,"ops":[]}"#).is_err());
        assert!(parse_batch(r#"{"version":1,"ops":[{"gpu":0,"op":"power-limit","value":"x"}]}"#).is_err());
        assert!(parse_batch(r#"{"version":1,"ops":[{"gpu":99,"op":"power-limit","value":"1"}]}"#).is_err());
        assert!(parse_batch(r#"{"version":1,"ops":[],"extra":1}"#).is_err());
        assert!(parse_batch(r#"{"version":1,"ops":[{"gpu":0,"op":"exec","value":"/bin/sh"}]}"#).is_err());
        let many = (0..65).map(|_| r#"{"gpu":0,"op":"fan-speed","value":"50"}"#).collect::<Vec<_>>().join(",");
        assert!(parse_batch(&format!(r#"{{"version":1,"ops":[{many}]}}"#)).is_err());
        assert_eq!(parse_batch(r#"{"version":1,"ops":[]}"#), Ok(vec![]));
    }
}
