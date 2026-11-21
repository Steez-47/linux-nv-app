//! GPU `Control` descriptors built from live NVML readings, and the mapping
//! from a requested control value to concrete operations.

use super::nvml;
use super::nvsettings;
use super::ops::{self, MizerMode, Op};
use super::state::GpuState;
use crate::error::{AppError, AppResult};
use crate::models::{ApplyTiming, Control, ControlKind, SelectOption};
use nvml_wrapper::Device;
use nvml_wrapper::enum_wrappers::device::Clock;
use nvml_wrapper::enums::device::FanControlPolicy;
use nvml_wrapper::error::NvmlError;
use serde_json::{Value, json};

pub const POWER_LIMIT: &str = "gpu.powerLimit";
pub const POWER_MIZER: &str = "gpu.powerMizer";
pub const PERSISTENCE: &str = "gpu.persistence";
pub const CLOCK_OFFSET: &str = "gpu.clockOffset";
pub const MEM_OFFSET: &str = "gpu.memOffset";
pub const LOCKED_CLOCKS: &str = "gpu.lockedClocks";
pub const MEM_LOCKED_CLOCKS: &str = "gpu.memLockedClocks";
pub const FAN_MODE: &str = "gpu.fanMode";
pub const FAN_SPEED: &str = "gpu.fanSpeed";
pub const DIGITAL_VIBRANCE: &str = "gpu.digitalVibrance";
pub const IMAGE_SHARPENING: &str = "gpu.imageSharpening";

/// Order in which saved values are replayed.
pub const APPLY_ORDER: [&str; 11] = [
    PERSISTENCE,
    POWER_MIZER,
    POWER_LIMIT,
    CLOCK_OFFSET,
    MEM_OFFSET,
    LOCKED_CLOCKS,
    MEM_LOCKED_CLOCKS,
    FAN_MODE,
    FAN_SPEED,
    DIGITAL_VIBRANCE,
    IMAGE_SHARPENING,
];

/// What it takes to apply a value.
#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    /// Root ops for the helper.
    pub ops: Vec<Op>,
    /// Unprivileged nvidia-settings assignments (X11 only).
    pub nvsettings: Vec<(String, i64)>,
    /// Values to persist: (control id, value, default).
    pub record: Vec<(String, Value, Value)>,
}

impl Plan {
    fn merge(&mut self, other: Plan) {
        self.ops.extend(other.ops);
        self.nvsettings.extend(other.nvsettings);
        self.record.extend(other.record);
    }
}

fn base(id: &str, label: &str, group: &str, kind: ControlKind, value: Value, default: Value) -> Control {
    Control {
        id: id.into(),
        label: label.into(),
        description: None,
        group: group.into(),
        kind,
        value,
        default,
        available: true,
        unavailable_reason: None,
        requires_privilege: true,
        apply_timing: ApplyTiming::Live,
        inherited: false,
        advanced: false,
    }
}

fn slider(min: f64, max: f64, step: f64, unit: Option<&str>) -> ControlKind {
    ControlKind::Slider { min, max, step, unit: unit.map(str::to_string) }
}

fn select(opts: &[(Value, &str, Option<&str>)]) -> ControlKind {
    ControlKind::Select {
        options: opts
            .iter()
            .map(|(v, l, d)| SelectOption { value: v.clone(), label: (*l).into(), description: d.map(str::to_string) })
            .collect(),
    }
}

trait ControlExt {
    fn desc(self, d: &str) -> Self;
    fn unavailable(self, reason: impl Into<String>) -> Self;
    fn advanced(self) -> Self;
    fn unprivileged(self) -> Self;
}

impl ControlExt for Control {
    fn desc(mut self, d: &str) -> Self {
        self.description = Some(d.into());
        self
    }
    fn unavailable(mut self, reason: impl Into<String>) -> Self {
        self.available = false;
        self.unavailable_reason = Some(reason.into());
        self
    }
    fn advanced(mut self) -> Self {
        self.advanced = true;
        self
    }
    fn unprivileged(mut self) -> Self {
        self.requires_privilege = false;
        self
    }
}

fn nv_reason(what: &str, e: &NvmlError) -> String {
    match e {
        NvmlError::NotSupported | NvmlError::FailedToLoadSymbol(_) => {
            format!("{what} isn't supported by this GPU or driver version.")
        }
        NvmlError::NoPermission => format!("{what}: the driver denied access to read this setting."),
        other => format!("{what} unavailable: {other}"),
    }
}

fn mizer_label(m: MizerMode) -> (&'static str, Option<&'static str>) {
    match m {
        MizerMode::Adaptive => ("Adaptive", Some("Clocks follow load (default)")),
        MizerMode::Max => ("Prefer maximum performance", Some("Keep clocks high while apps run")),
        MizerMode::Auto => ("Auto", Some("Let the driver decide")),
        MizerMode::Consistent => ("Prefer consistent performance", Some("Lock to base clocks")),
    }
}

/// nvidia-settings PowerMizer values (GpuPowerMizerMode).
fn mizer_from_nvs(v: i64) -> Option<MizerMode> {
    match v {
        0 => Some(MizerMode::Adaptive),
        1 => Some(MizerMode::Max),
        2 => Some(MizerMode::Auto),
        _ => None,
    }
}

fn mizer_to_nvs(m: MizerMode) -> Option<i64> {
    match m {
        MizerMode::Adaptive => Some(0),
        MizerMode::Max => Some(1),
        MizerMode::Auto => Some(2),
        MizerMode::Consistent => None,
    }
}

/// Whole watts (as an integer so JSON values compare equal to user input).
fn round_w(mw: u32) -> u32 {
    (mw + 500) / 1000
}

/// Fan backend in use for a GPU.
#[derive(Debug, Clone, Copy, PartialEq)]
enum FanBackend {
    Nvml,
    NvSettings,
    None,
}

fn fan_backend(d: &Device) -> (FanBackend, Option<String>) {
    match d.num_fans() {
        Ok(0) => return (FanBackend::None, Some("This GPU has no controllable fans.".into())),
        Err(e) => return (FanBackend::None, Some(nv_reason("Fan control", &e))),
        Ok(_) => {}
    }
    match d.fan_control_policy(0) {
        Ok(_) => (FanBackend::Nvml, None),
        Err(e) => {
            if nvsettings::unavailable_reason().is_none() && nvsettings::query_int("[gpu:0]/GPUFanControlState").is_some() {
                (FanBackend::NvSettings, None)
            } else {
                (FanBackend::None, Some(nv_reason("Fan control", &e)))
            }
        }
    }
}

/// Build every control for one GPU.
pub fn build(index: u32, state: &GpuState) -> AppResult<Vec<Control>> {
    let d = nvml::device(index)?;
    let uuid = d.uuid().unwrap_or_default();
    let mut out = Vec::new();

    // ── Power ──
    let pl = match (d.power_management_limit_constraints(), d.power_management_limit(), d.power_management_limit_default()) {
        (Ok(c), Ok(cur), Ok(def)) => base(
            POWER_LIMIT,
            "Power limit",
            "Power",
            slider(round_w(c.min_limit) as f64, round_w(c.max_limit) as f64, 1.0, Some("W")),
            json!(round_w(cur)),
            json!(round_w(def)),
        )
        .desc("Maximum board power the GPU may draw. Lower = cooler and quieter, higher = more headroom."),
        (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => {
            base(POWER_LIMIT, "Power limit", "Power", slider(0.0, 0.0, 1.0, Some("W")), Value::Null, Value::Null)
                .unavailable(nv_reason("Power limit control", &e))
        }
    };
    out.push(pl);

    let mizer_default = json!(MizerMode::Adaptive.as_str());
    let mizer = match d.power_mizer_mode() {
        Ok(info) => {
            let opts: Vec<(Value, &str, Option<&str>)> =
                [MizerMode::Adaptive, MizerMode::Max, MizerMode::Auto, MizerMode::Consistent]
                    .into_iter()
                    .filter(|m| ops::mizer_supported(info.supported.bits(), *m))
                    .map(|m| {
                        let (l, ds) = mizer_label(m);
                        (json!(m.as_str()), l, ds)
                    })
                    .collect();
            base(
                POWER_MIZER,
                "Performance mode",
                "Power",
                select(&opts),
                json!(MizerMode::from_nvml(info.current).as_str()),
                mizer_default,
            )
            .desc("PowerMizer preference: how aggressively the GPU raises clocks.")
        }
        Err(e) => {
            let opts: Vec<(Value, &str, Option<&str>)> = [MizerMode::Adaptive, MizerMode::Max, MizerMode::Auto]
                .into_iter()
                .map(|m| {
                    let (l, ds) = mizer_label(m);
                    (json!(m.as_str()), l, ds)
                })
                .collect();
            let c = base(POWER_MIZER, "Performance mode", "Power", select(&opts), mizer_default.clone(), mizer_default)
                .desc("PowerMizer preference: how aggressively the GPU raises clocks.")
                .unprivileged();
            match nvsettings::unavailable_reason() {
                None => match nvsettings::query_int(&format!("[gpu:{index}]/GpuPowerMizerMode")).and_then(mizer_from_nvs) {
                    Some(m) => Control { value: json!(m.as_str()), ..c },
                    None => c.unavailable(nv_reason("PowerMizer", &e)),
                },
                Some(r) => c.unavailable(format!("{} {r}", nv_reason("PowerMizer via NVML", &e))),
            }
        }
    };
    out.push(mizer);

    let persistence = base(PERSISTENCE, "Persistence mode", "Power", ControlKind::Toggle, json!(false), json!(false))
        .desc("Keep the driver initialised when no client is using the GPU. Mostly useful for headless/compute setups.")
        .advanced();
    out.push(match d.is_in_persistent_mode() {
        Ok(on) => Control { value: json!(on), ..persistence },
        Err(e) => persistence.unavailable(nv_reason("Persistence mode", &e)),
    });

    // ── Clocks ──
    for (id, label, clock, step, desc) in [
        (
            CLOCK_OFFSET,
            "Core clock offset",
            Clock::Graphics,
            5.0,
            "Shifts the whole GPU voltage/frequency curve. Increase in small steps and test for stability.",
        ),
        (
            MEM_OFFSET,
            "Memory clock offset",
            Clock::Memory,
            10.0,
            "Memory clock offset as reported by the driver (data-rate MHz). Too high causes artefacts or crashes.",
        ),
    ] {
        let c = base(id, label, "Clocks", slider(0.0, 0.0, step, Some("MHz")), json!(0), json!(0)).desc(desc);
        out.push(match (ops::offset_range(&d, clock), ops::current_offset(&d, clock)) {
            (Ok((min, max)), Ok(cur)) => Control { kind: slider(min as f64, max as f64, step, Some("MHz")), value: json!(cur), ..c },
            (Err(e), _) | (_, Err(e)) => c.unavailable(nv_reason(label, &e)),
        });
    }

    let locked_value = state.live_value(&uuid, LOCKED_CLOCKS).cloned().unwrap_or(json!(0));
    let locked = base(LOCKED_CLOCKS, "Lock max GPU clock", "Clocks", slider(0.0, 0.0, 15.0, Some("MHz")), locked_value, json!(0))
        .desc("Caps the core clock (useful for undervolting with an offset). 0 = unlocked.")
        .advanced();
    out.push(match ops::graphics_clock_range(&d) {
        Ok((_, max)) => Control { kind: slider(0.0, max as f64, 15.0, Some("MHz")), ..locked },
        Err(e) => locked.unavailable(nv_reason("Clock locking", &e)),
    });

    let mem_locked_value = state.live_value(&uuid, MEM_LOCKED_CLOCKS).cloned().unwrap_or(json!(0));
    let mem_locked = base(MEM_LOCKED_CLOCKS, "Lock memory clock", "Clocks", select(&[]), mem_locked_value, json!(0))
        .desc("Pins the memory clock to one of the supported frequencies.")
        .advanced();
    out.push(match d.supported_memory_clocks() {
        Ok(clocks) if !clocks.is_empty() => {
            let labels: Vec<String> = clocks.iter().map(|c| format!("{c} MHz")).collect();
            let mut opts: Vec<(Value, &str, Option<&str>)> = vec![(json!(0), "Unlocked", Some("Driver default"))];
            opts.extend(clocks.iter().zip(labels.iter()).map(|(c, l)| (json!(c), l.as_str(), None)));
            Control { kind: select(&opts), ..mem_locked }
        }
        Ok(_) => mem_locked.unavailable("The driver reports no lockable memory clocks."),
        Err(e) => mem_locked.unavailable(nv_reason("Memory clock locking", &e)),
    });

    // ── Cooling ──
    let fan_opts = [
        (json!("auto"), "Automatic", Some("Driver fan curve")),
        (json!("manual"), "Manual", Some("Fixed speed (you must watch temperatures)")),
    ];
    let (backend, fan_reason) = fan_backend(&d);
    let (min_pct, max_pct) = d.min_max_fan_speed().unwrap_or((0, 100));
    let fans = d.num_fans().unwrap_or(0);
    let speeds: Vec<u32> = (0..fans).filter_map(|i| d.fan_speed(i).ok()).collect();
    let avg = if speeds.is_empty() { min_pct } else { speeds.iter().sum::<u32>() / speeds.len() as u32 };
    let speed_value = avg.clamp(min_pct, max_pct);
    let manual = match backend {
        FanBackend::Nvml => (0..fans).any(|i| matches!(d.fan_control_policy(i), Ok(FanControlPolicy::Manual))),
        FanBackend::NvSettings => nvsettings::query_int(&format!("[gpu:{index}]/GPUFanControlState")) == Some(1),
        FanBackend::None => false,
    };
    let mut fan_mode = base(
        FAN_MODE,
        "Fan control",
        "Cooling",
        select(&fan_opts),
        json!(if manual { "manual" } else { "auto" }),
        json!("auto"),
    );
    let mut fan_speed = base(
        FAN_SPEED,
        "Fan speed",
        "Cooling",
        slider(min_pct as f64, max_pct as f64, 1.0, Some("%")),
        json!(speed_value),
        json!(speed_value),
    )
    .desc("Applied to all fans. Only used in Manual mode.");
    if backend == FanBackend::NvSettings {
        fan_mode = fan_mode.unprivileged().desc("Via nvidia-settings (requires Coolbits).");
        fan_speed = fan_speed.unprivileged();
    }
    if let Some(r) = fan_reason {
        fan_mode = fan_mode.unavailable(r.clone());
        fan_speed = fan_speed.unavailable(r);
    } else if !manual {
        fan_speed = fan_speed.unavailable("Set fan control to Manual first");
    }
    out.push(fan_mode);
    out.push(fan_speed);

    // ── Display (nvidia-settings, X11 only) ──
    let nvs_reason = nvsettings::unavailable_reason();
    let vib = base(DIGITAL_VIBRANCE, "Digital vibrance", "Display", slider(-1024.0, 1023.0, 1.0, None), json!(0), json!(0))
        .desc("Colour saturation boost applied by the display engine.")
        .unprivileged();
    out.push(match &nvs_reason {
        Some(r) => vib.unavailable(r.clone()),
        None => match nvsettings::query_int("DigitalVibrance") {
            Some(v) => Control { value: json!(v), ..vib },
            None => vib.unavailable("nvidia-settings did not report DigitalVibrance for any display."),
        },
    });
    let sharp = base(IMAGE_SHARPENING, "Image sharpening", "Display", ControlKind::Toggle, json!(false), json!(false))
        .desc("Driver-level sharpening filter on the display output.")
        .unprivileged();
    out.push(match &nvs_reason {
        Some(r) => sharp.unavailable(r.clone()),
        None => match nvsettings::query_int("ImageSharpening") {
            Some(v) => Control { value: json!(v != 0), ..sharp },
            None => sharp.unavailable("This driver/display does not expose image sharpening via nvidia-settings."),
        },
    });

    Ok(out)
}

fn as_int(v: &Value, id: &str) -> AppResult<i64> {
    v.as_f64()
        .filter(|f| f.is_finite())
        .map(|f| f.round() as i64)
        .ok_or_else(|| AppError::InvalidInput(format!("{id} expects a number, got {v}")))
}

fn as_str<'a>(v: &'a Value, id: &str) -> AppResult<&'a str> {
    v.as_str().ok_or_else(|| AppError::InvalidInput(format!("{id} expects a string, got {v}")))
}

fn as_bool(v: &Value, id: &str) -> AppResult<bool> {
    match v {
        Value::Bool(b) => Ok(*b),
        Value::Number(n) if n.as_i64() == Some(0) || n.as_i64() == Some(1) => Ok(n.as_i64() == Some(1)),
        _ => Err(AppError::InvalidInput(format!("{id} expects true/false, got {v}"))),
    }
}

fn to_u32(n: i64, id: &str) -> AppResult<u32> {
    u32::try_from(n).map_err(|_| AppError::InvalidInput(format!("{id}: {n} is out of range")))
}

fn to_i32(n: i64, id: &str) -> AppResult<i32> {
    i32::try_from(n).map_err(|_| AppError::InvalidInput(format!("{id}: {n} is out of range")))
}

/// Turn a requested `value` for control `id` into a validated plan.
/// `controls` is the current control list (used for availability & ranges).
pub fn plan(index: u32, controls: &[Control], id: &str, value: &Value) -> AppResult<Plan> {
    let c = controls
        .iter()
        .find(|c| c.id == id)
        .ok_or_else(|| AppError::NotFound(format!("Unknown GPU control {id}")))?;
    let fan_mode_ctl = controls.iter().find(|c| c.id == FAN_MODE);
    // fanSpeed is gated on Manual mode, but fanMode=manual itself sets a speed.
    if id == FAN_SPEED
        && let Some(f) = fan_mode_ctl.filter(|f| !f.available)
    {
        return Err(AppError::Unsupported(f.unavailable_reason.clone().unwrap_or_else(|| "Fan control is unavailable".into())));
    }
    if !c.available && id != FAN_SPEED {
        return Err(AppError::Unsupported(c.unavailable_reason.clone().unwrap_or_else(|| format!("{} is unavailable", c.label))));
    }
    let d = nvml::device(index)?;
    let rec = |v: Value| vec![(id.to_string(), v, c.default.clone())];
    let validate = |op: Op| -> AppResult<Op> { op.validate(&d).map(|_| op).map_err(AppError::InvalidInput) };
    let mut p = Plan::default();
    match id {
        POWER_LIMIT => {
            let w = to_u32(as_int(value, id)?, id)?;
            p.ops.push(validate(Op::PowerLimit(w))?);
            p.record = rec(json!(w));
        }
        CLOCK_OFFSET | MEM_OFFSET => {
            let v = to_i32(as_int(value, id)?, id)?;
            let op = if id == CLOCK_OFFSET { Op::ClockOffset(v) } else { Op::MemOffset(v) };
            p.ops.push(validate(op)?);
            p.record = rec(json!(v));
        }
        LOCKED_CLOCKS => {
            let mut v = to_u32(as_int(value, id)?, id)?;
            if v != 0 {
                let (min, max) = ops::graphics_clock_range(&d).map_err(|e| AppError::Other(e.to_string()))?;
                v = v.clamp(min, max);
            }
            p.ops.push(validate(Op::LockedClocks(v))?);
            p.record = rec(json!(v));
        }
        MEM_LOCKED_CLOCKS => {
            let v = to_u32(as_int(value, id)?, id)?;
            p.ops.push(validate(Op::MemLockedClocks(v))?);
            p.record = rec(json!(v));
        }
        PERSISTENCE => {
            let b = as_bool(value, id)?;
            p.ops.push(validate(Op::Persistence(b))?);
            p.record = rec(json!(b));
        }
        POWER_MIZER => {
            let s = as_str(value, id)?;
            let m = MizerMode::parse(s).ok_or_else(|| AppError::InvalidInput(format!("Unknown performance mode {s:?}")))?;
            if c.requires_privilege {
                p.ops.push(validate(Op::PowerMizer(m))?);
            } else {
                let v = mizer_to_nvs(m)
                    .ok_or_else(|| AppError::InvalidInput(format!("{s} is not available via nvidia-settings")))?;
                p.nvsettings.push((format!("[gpu:{index}]/GpuPowerMizerMode"), v));
            }
            p.record = rec(json!(m.as_str()));
        }
        FAN_MODE => {
            let s = as_str(value, id)?;
            let manual = match s {
                "manual" => true,
                "auto" => false,
                _ => return Err(AppError::InvalidInput(format!("Fan control must be auto or manual, got {s:?}"))),
            };
            let speed_ctl = controls.iter().find(|c| c.id == FAN_SPEED);
            let speed = speed_ctl.map(|c| as_int(&c.value, FAN_SPEED)).transpose()?.unwrap_or(50);
            let speed = to_u32(speed, FAN_SPEED)?;
            let speed_default = speed_ctl.map(|c| c.default.clone()).unwrap_or(Value::Null);
            if c.requires_privilege {
                p.ops.push(validate(Op::FanManual(manual))?);
                if manual {
                    p.ops.push(validate(Op::FanSpeed(speed))?);
                }
            } else {
                p.nvsettings.push((format!("[gpu:{index}]/GPUFanControlState"), manual as i64));
                if manual {
                    for f in 0..d.num_fans().unwrap_or(0) {
                        p.nvsettings.push((format!("[fan:{f}]/GPUTargetFanSpeed"), speed as i64));
                    }
                }
            }
            p.record = rec(json!(s));
            // fanSpeed is only meaningful in manual mode; drop it when going auto.
            p.record.push((
                FAN_SPEED.into(),
                if manual { json!(speed) } else { Value::Null },
                if manual { Value::Null } else { speed_default },
            ));
        }
        FAN_SPEED => {
            if fan_mode_ctl.map(|f| f.value != json!("manual")).unwrap_or(true) {
                return Err(AppError::InvalidInput("Set fan control to Manual first".into()));
            }
            let v = to_u32(as_int(value, id)?, id)?;
            if c.requires_privilege {
                p.ops.push(validate(Op::FanSpeed(v))?);
            } else {
                for f in 0..d.num_fans().unwrap_or(0) {
                    p.nvsettings.push((format!("[fan:{f}]/GPUTargetFanSpeed"), v as i64));
                }
            }
            p.record = vec![(id.to_string(), json!(v), Value::Null)];
        }
        DIGITAL_VIBRANCE => {
            let v = as_int(value, id)?;
            if !(-1024..=1023).contains(&v) {
                return Err(AppError::InvalidInput(format!("Digital vibrance must be between -1024 and 1023, got {v}")));
            }
            p.nvsettings.push(("DigitalVibrance".into(), v));
            p.record = rec(json!(v));
        }
        IMAGE_SHARPENING => {
            let b = as_bool(value, id)?;
            p.nvsettings.push(("ImageSharpening".into(), b as i64));
            p.record = rec(json!(b));
        }
        _ => return Err(AppError::NotFound(format!("Unknown GPU control {id}"))),
    }
    Ok(p)
}

/// Plan for re-applying saved values (in a safe order). Invalid/unavailable
/// entries are skipped with a log line rather than failing the whole batch.
pub fn plan_saved(index: u32, controls: &[Control], saved: &std::collections::BTreeMap<String, Value>) -> Plan {
    let mut p = Plan::default();
    for id in APPLY_ORDER {
        let Some(v) = saved.get(id) else { continue };
        // fanSpeed is applied as part of fanMode=manual (which reads the saved speed below).
        if id == FAN_SPEED {
            continue;
        }
        let mut controls_for = controls.to_vec();
        if id == FAN_MODE
            && let Some(speed) = saved.get(FAN_SPEED)
            && let Some(c) = controls_for.iter_mut().find(|c| c.id == FAN_SPEED)
        {
            c.value = speed.clone();
        }
        match plan(index, &controls_for, id, v) {
            Ok(sub) => p.merge(sub),
            Err(e) => log::warn!("gpu {index}: skipping saved {id}={v}: {e}"),
        }
    }
    p
}

/// Plan for restoring defaults: everything the user saved, plus readable
/// controls whose live value differs from the driver default.
pub fn plan_reset(index: u32, controls: &[Control], saved: Option<&std::collections::BTreeMap<String, Value>>) -> Plan {
    let mut p = Plan::default();
    for id in APPLY_ORDER {
        if id == FAN_SPEED {
            continue;
        }
        let Some(c) = controls.iter().find(|c| c.id == id) else { continue };
        let was_saved = saved.map(|s| s.contains_key(id)).unwrap_or(false);
        let live_differs = matches!(id, POWER_LIMIT | CLOCK_OFFSET | MEM_OFFSET | FAN_MODE) && c.value != c.default;
        if !(c.available && (was_saved || live_differs)) || c.default.is_null() {
            continue;
        }
        match plan(index, controls, id, &c.default) {
            Ok(sub) => p.merge(sub),
            Err(e) => log::warn!("gpu {index}: cannot reset {id}: {e}"),
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_coercion() {
        assert_eq!(as_int(&json!(220.4), "x").unwrap(), 220);
        assert_eq!(as_int(&json!(-15), "x").unwrap(), -15);
        assert!(as_int(&json!("220"), "x").is_err());
        assert!(as_bool(&json!(1), "x").unwrap());
        assert!(as_bool(&json!("yes"), "x").is_err());
        assert!(to_u32(-1, "x").is_err());
        assert!(to_i32(i64::MAX, "x").is_err());
    }

    #[test]
    fn mizer_nvs_mapping() {
        for m in [MizerMode::Adaptive, MizerMode::Max, MizerMode::Auto] {
            assert_eq!(mizer_from_nvs(mizer_to_nvs(m).unwrap()), Some(m));
        }
        assert_eq!(mizer_to_nvs(MizerMode::Consistent), None);
    }
}
