use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

use parking_lot::Mutex;
use serde_json::{Value, json};

use super::{discovery, files, find_game, launcher};
use crate::{
    error::{AppError, AppResult},
    models::{
        ApplyTiming, Control, ControlKind, EnvVar, GLOBAL_PROFILE_ID, GameRuntime, LaunchPreview,
        SelectOption,
    },
    paths,
};

type Values = BTreeMap<String, Value>;
static PROFILE_LOCK: Mutex<()> = Mutex::new(());

pub(super) fn valid_id_part(part: &str) -> bool {
    !part.is_empty()
        && part.len() <= 180
        && part
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        && !matches!(part, "." | "..")
}

pub(super) fn profile_path(id: &str) -> AppResult<PathBuf> {
    if id == GLOBAL_PROFILE_ID {
        return Ok(paths::profiles_dir().join("global.toml"));
    }
    let (source, game) = id
        .split_once(':')
        .filter(|(source, game)| {
            matches!(*source, "steam" | "heroic" | "lutris" | "manual")
                && valid_id_part(game)
                && (*source != "steam" || super::active::steam_id(game.as_bytes()).is_some())
        })
        .ok_or_else(|| AppError::InvalidInput(format!("Invalid profile id: {id}")))?;
    Ok(paths::profiles_dir().join(format!("{source}_{game}.toml")))
}

fn read(id: &str) -> AppResult<Values> {
    let path = profile_path(id)?;
    match fs::read_to_string(&path) {
        Ok(text) => toml::from_str(&text).map_err(|error| {
            AppError::InvalidInput(format!("Invalid profile {}: {error}", path.display()))
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Values::new()),
        Err(error) => Err(error.into()),
    }
}

fn save(id: &str, values: &Values) -> AppResult<bool> {
    let path = profile_path(id)?;
    if values.is_empty() {
        match fs::remove_file(path) {
            Ok(()) => return Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error.into()),
        }
    } else {
        let text =
            toml::to_string_pretty(values).map_err(|error| AppError::Other(error.to_string()))?;
        files::atomic_write(&path, text.as_bytes())?;
    }
    Ok(true)
}

struct Context {
    dxvk: bool,
    proton: bool,
    rtx50: bool,
    tools: BTreeSet<&'static str>,
}

impl Context {
    fn for_runtime(runtime: &GameRuntime) -> Self {
        static RTX50: OnceLock<bool> = OnceLock::new();
        let dxvk = !matches!(runtime, GameRuntime::Native);
        let proton = matches!(runtime, GameRuntime::Proton { .. } | GameRuntime::Unknown);
        let rtx50 = dxvk
            && *RTX50.get_or_init(|| {
                Command::new("nvidia-smi")
                    .args(["--query-gpu=name", "--format=csv,noheader"])
                    .output()
                    .is_ok_and(|output| {
                        output.status.success()
                            && String::from_utf8_lossy(&output.stdout)
                                .lines()
                                .any(|name| name.contains("GeForce RTX 50"))
                    })
            });
        let tools = ["gamemoderun", "mangohud", "gamescope"]
            .into_iter()
            .filter(|cmd| executable(cmd))
            .collect();
        Self {
            dxvk,
            proton,
            rtx50,
            tools,
        }
    }
}

pub(super) fn executable(path: impl AsRef<Path>) -> bool {
    let path = path.as_ref();
    let is_executable = |path: &Path| {
        fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    if path.components().count() > 1 || path.is_absolute() {
        return is_executable(path);
    }
    std::env::var_os("PATH").is_some_and(|paths| {
        std::env::split_paths(&paths).any(|dir| is_executable(&dir.join(path)))
    })
}

fn option(value: Value, label: impl Into<String>) -> SelectOption {
    SelectOption {
        value,
        label: label.into(),
        description: None,
    }
}

fn select(pairs: &[(&str, &str)]) -> ControlKind {
    ControlKind::Select {
        options: pairs
            .iter()
            .map(|(value, label)| option(json!(value), *label))
            .collect(),
    }
}

fn presets() -> ControlKind {
    let mut options = vec![
        option(json!("default"), "App default"),
        option(json!("render_preset_latest"), "Latest / Recommended"),
    ];
    options.extend(('a'..='o').map(|letter| {
        option(
            json!(format!("render_preset_{letter}")),
            format!("Preset {}", letter.to_ascii_uppercase()),
        )
    }));
    ControlKind::Select { options }
}

fn modes() -> ControlKind {
    select(&[
        ("default", "App default"),
        ("dlaa", "DLAA (native)"),
        ("quality", "Quality"),
        ("balanced", "Balanced"),
        ("performance", "Performance"),
        ("ultra_performance", "Ultra Performance"),
        ("custom", "Custom scale"),
    ])
}

fn slider(min: f64, max: f64, unit: &str) -> ControlKind {
    ControlKind::Slider {
        min,
        max,
        step: 1.0,
        unit: Some(unit.into()),
    }
}

fn text(placeholder: &str) -> ControlKind {
    ControlKind::Text {
        placeholder: Some(placeholder.to_owned()),
    }
}

fn definitions() -> Vec<Control> {
    use ControlKind::Toggle;
    macro_rules! control {
        ($id:literal, $label:literal, $group:literal, $kind:expr, $default:expr, $description:literal $(, $advanced:literal)?) => {
            Control {
                id: $id.into(), label: $label.into(), group: $group.into(), kind: $kind,
                default: json!($default), value: json!($default), description: Some($description.into()),
                available: true, unavailable_reason: None, requires_privilege: false,
                apply_timing: ApplyTiming::NextLaunch, inherited: false,
                advanced: false $(|| $advanced)?,
            }
        };
    }
    let multi_frame = ControlKind::Select {
        options: (0..=5)
            .map(|n| {
                let label = match n {
                    0 => "App controlled".into(),
                    1 => "2×".into(),
                    _ => format!("{}× (RTX 50)", n + 1),
                };
                option(json!(n), label)
            })
            .collect(),
    };
    vec![
        control!(
            "dlss.sr.override",
            "Override Super Resolution",
            "Super Resolution",
            Toggle,
            false,
            "Enable driver overrides for DLSS Super Resolution."
        ),
        control!(
            "dlss.sr.preset",
            "Model preset",
            "Super Resolution",
            presets(),
            "default",
            "Choose the DLSS Super Resolution model preset."
        ),
        control!(
            "dlss.sr.mode",
            "Quality mode",
            "Super Resolution",
            modes(),
            "default",
            "Choose the DLSS scaling mode."
        ),
        control!(
            "dlss.sr.scale",
            "Custom render scale",
            "Super Resolution",
            slider(33.0, 100.0, "%"),
            67,
            "Set the render resolution as a percentage of output resolution."
        ),
        control!(
            "dlss.rr.override",
            "Override Ray Reconstruction",
            "Ray Reconstruction",
            Toggle,
            false,
            "Enable driver overrides for DLSS Ray Reconstruction."
        ),
        control!(
            "dlss.rr.preset",
            "Model preset",
            "Ray Reconstruction",
            presets(),
            "default",
            "Choose the DLSS Ray Reconstruction model preset."
        ),
        control!(
            "dlss.rr.mode",
            "Quality mode",
            "Ray Reconstruction",
            modes(),
            "default",
            "Choose the DLSS Ray Reconstruction scaling mode."
        ),
        control!(
            "dlss.fg.override",
            "Override Frame Generation",
            "Frame Generation",
            Toggle,
            false,
            "Enable driver overrides for DLSS Frame Generation."
        ),
        control!(
            "dlss.fg.preset",
            "Model preset",
            "Frame Generation",
            presets(),
            "default",
            "Choose the DLSS Frame Generation model preset."
        ),
        control!(
            "dlss.fg.multiFrame",
            "Multi Frame Generation",
            "Frame Generation",
            multi_frame,
            0,
            "Choose the output multiplier. Multipliers of 3× or higher require a GeForce RTX 50 Series GPU."
        ),
        control!(
            "dlss.fg.mode",
            "Frame Generation mode",
            "Frame Generation",
            select(&[
                ("default", "App default"),
                ("on", "On"),
                ("off", "Off"),
                ("auto", "Auto"),
                ("dynamic", "Dynamic")
            ]),
            "default",
            "Choose how the driver enables Frame Generation."
        ),
        control!(
            "dlss.fg.dynamicTarget",
            "Dynamic target",
            "Frame Generation",
            slider(0.0, 360.0, "fps"),
            0,
            "Target output frame rate for Dynamic Frame Generation. Zero uses the driver default.",
            true
        ),
        control!(
            "dlss.streamline",
            "Streamline DLSS override",
            "Libraries",
            Toggle,
            false,
            "Enable the Streamline DLSS driver override.",
            true
        ),
        control!(
            "dlss.ngxUpdater",
            "Auto-update DLSS (NGX updater)",
            "Libraries",
            Toggle,
            false,
            "Allow Proton to download DLSS updates into the game prefix."
        ),
        control!(
            "dlss.indicator",
            "Show DLSS indicator",
            "Libraries",
            Toggle,
            false,
            "Show the NVIDIA overlay that reports active DLSS features."
        ),
        control!(
            "nv.smoothMotion",
            "Smooth Motion",
            "Latency & Frame pacing",
            Toggle,
            false,
            "Enable driver frame generation. Avoid combining it with DLSS Frame Generation."
        ),
        control!(
            "nv.reflex",
            "Reflex (Vulkan layer)",
            "Latency & Frame pacing",
            Toggle,
            false,
            "Enable Reflex support in DXVK-NVAPI."
        ),
        control!(
            "nv.shaderCacheSize",
            "Shader cache size",
            "Latency & Frame pacing",
            slider(0.0, 128.0, "GB"),
            0,
            "Set the NVIDIA shader disk cache limit. Zero uses the driver default.",
            true
        ),
        control!(
            "perf.fpsLimit",
            "Frame rate limit",
            "Latency & Frame pacing",
            slider(0.0, 360.0, "fps"),
            0,
            "Limit frame rate in DXVK and VKD3D. Zero leaves the limit unset."
        ),
        control!(
            "wrap.gamemode",
            "Feral GameMode",
            "Wrappers",
            Toggle,
            false,
            "Start the game through gamemoderun."
        ),
        control!(
            "wrap.mangohud",
            "MangoHud",
            "Wrappers",
            Toggle,
            false,
            "Start the game with the MangoHud performance overlay."
        ),
        control!(
            "wrap.gamescope",
            "Gamescope",
            "Wrappers",
            Toggle,
            false,
            "Start the game inside the Gamescope compositor.",
            true
        ),
        control!(
            "wrap.gamescopeArgs",
            "Gamescope arguments",
            "Wrappers",
            text("-W 2560 -H 1440 -f"),
            "",
            "Pass shell-quoted arguments to Gamescope.",
            true
        ),
        control!(
            "proton.hdr",
            "HDR",
            "Proton",
            Toggle,
            false,
            "Enable HDR in Proton and DXVK."
        ),
        control!(
            "proton.wayland",
            "Native Wayland (Proton)",
            "Proton",
            Toggle,
            false,
            "Use Proton’s native Wayland driver.",
            true
        ),
        control!(
            "proton.ntsync",
            "NTSync",
            "Proton",
            Toggle,
            false,
            "Enable NTSync for Proton.",
            true
        ),
        control!(
            "proton.log",
            "Proton log",
            "Proton",
            Toggle,
            false,
            "Write a Proton debug log for the next launch.",
            true
        ),
        control!(
            "env.custom",
            "Custom environment variables",
            "Environment",
            text("KEY=VALUE KEY2='value with spaces'"),
            "",
            "Add shell-quoted KEY=VALUE assignments to the game environment.",
            true
        ),
    ]
}

fn tool(id: &str) -> Option<&'static str> {
    match id {
        "wrap.gamemode" => Some("gamemoderun"),
        "wrap.mangohud" => Some("mangohud"),
        "wrap.gamescope" | "wrap.gamescopeArgs" => Some("gamescope"),
        _ => None,
    }
}

fn reason(id: &str, context: &Context, values: &Values) -> Option<String> {
    let dxvk_control = id.starts_with("dlss.sr.")
        || id.starts_with("dlss.rr.")
        || id.starts_with("dlss.fg.")
        || matches!(id, "dlss.streamline" | "nv.reflex" | "perf.fpsLimit");
    if !context.dxvk && dxvk_control {
        return Some("Requires a game running through Wine or Proton".into());
    }
    if !context.proton && (id.starts_with("proton.") || id == "dlss.ngxUpdater") {
        return Some("Requires a game running through Proton".into());
    }
    if let Some(tool) = tool(id)
        && !context.tools.contains(tool)
    {
        return Some(format!("Install {tool} to use this setting"));
    }
    if id == "dlss.sr.scale" && values.get("dlss.sr.mode").and_then(Value::as_str) != Some("custom")
    {
        return Some("Set quality mode to Custom scale".into());
    }
    if id == "dlss.fg.multiFrame"
        && !context.rtx50
        && values
            .get(id)
            .and_then(Value::as_u64)
            .is_some_and(|n| n >= 2)
    {
        return Some("Multipliers of 3× or higher require a GeForce RTX 50 Series GPU".into());
    }
    None
}

fn runtime_for(id: &str) -> AppResult<GameRuntime> {
    if id == GLOBAL_PROFILE_ID {
        return Ok(GameRuntime::Unknown);
    }
    Ok(find_game(id)?.runtime)
}

fn layers(id: &str) -> AppResult<(Values, Option<Values>)> {
    let global = read(GLOBAL_PROFILE_ID)?;
    let local = if id == GLOBAL_PROFILE_ID {
        None
    } else {
        Some(read(id)?)
    };
    Ok((global, local))
}

fn effective(global: &Values, local: Option<&Values>, controls: &[Control]) -> Values {
    controls
        .iter()
        .map(|control| {
            let value = local
                .and_then(|values| values.get(&control.id))
                .or_else(|| global.get(&control.id))
                .filter(|v| !v.is_null())
                .unwrap_or(&control.default);
            (control.id.clone(), value.clone())
        })
        .collect()
}

fn controls(id: &str, global: &Values, local: Option<&Values>, context: &Context) -> Vec<Control> {
    let mut controls = definitions();
    let values = effective(global, local, &controls);
    for control in &mut controls {
        control.value = if id == GLOBAL_PROFILE_ID {
            values
                .get(&control.id)
                .cloned()
                .unwrap_or_else(|| control.default.clone())
        } else {
            local
                .and_then(|v| v.get(&control.id))
                .cloned()
                .unwrap_or(Value::Null)
        };
        control.inherited = id != GLOBAL_PROFILE_ID && control.value.is_null();
        control.unavailable_reason = reason(&control.id, context, &values);
        control.available = control.unavailable_reason.is_none();
        if control.id == "dlss.fg.multiFrame"
            && !context.rtx50
            && let ControlKind::Select { options } = &mut control.kind
        {
            // Keep the current value visible even if it came from another machine.
            options.retain(|opt| {
                opt.value.as_u64().is_some_and(|n| n < 2) || opt.value == control.value
            });
        }
    }
    controls
}

pub(super) fn list(id: &str) -> AppResult<Vec<Control>> {
    let runtime = runtime_for(id)?;
    let context = Context::for_runtime(&runtime);
    let _lock = PROFILE_LOCK.lock();
    let (global, local) = layers(id)?;
    Ok(controls(id, &global, local.as_ref(), &context))
}

fn parse_args(input: &str, label: &str) -> AppResult<Vec<String>> {
    shlex::split(input)
        .filter(|args| args.iter().all(|arg| !arg.contains('\0')))
        .ok_or_else(|| AppError::InvalidInput(format!("Invalid quoting or characters in {label}")))
}

fn custom_env(input: &str) -> AppResult<Vec<(String, String)>> {
    parse_args(input, "custom environment variables")?
        .into_iter()
        .map(|arg| {
            let (key, value) = arg
                .split_once('=')
                .filter(|(key, _)| {
                    let mut chars = key.bytes();
                    chars
                        .next()
                        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
                        && chars.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                })
                .ok_or_else(|| {
                    AppError::InvalidInput(format!(
                        "Expected a KEY=VALUE assignment for {}",
                        arg.split('=').next().unwrap_or_default()
                    ))
                })?;
            Ok((key.to_owned(), value.to_owned()))
        })
        .collect()
}

fn validate(control: &Control, value: &Value) -> AppResult<Value> {
    let value = match &control.kind {
        ControlKind::Toggle if value.is_boolean() => Some(value.clone()),
        ControlKind::Slider { min, max, .. } => value
            .as_f64()
            .filter(|n| n >= min && n <= max && n.fract() == 0.0)
            .map(|n| json!(n as u64)),
        ControlKind::Text { .. } => value.as_str().map(|text| json!(text)),
        ControlKind::Select { options } => options
            .iter()
            .find(|opt| opt.value == *value)
            .map(|opt| opt.value.clone()),
        _ => None,
    }
    .ok_or_else(|| AppError::InvalidInput(format!("Invalid value for {}", control.label)))?;
    if let Some(text) = value.as_str() {
        if control.id == "env.custom" {
            custom_env(text)?;
        } else if control.id == "wrap.gamescopeArgs" {
            parse_args(text, "Gamescope arguments")?;
        }
    }
    Ok(value)
}

pub(super) fn set(id: &str, control_id: &str, value: Value) -> AppResult<(Control, bool)> {
    let runtime = runtime_for(id)?;
    let context = Context::for_runtime(&runtime);
    let updated = {
        let _lock = PROFILE_LOCK.lock();
        let (mut global, mut local) = layers(id)?;
        let definitions = definitions();
        let control = definitions
            .iter()
            .find(|c| c.id == control_id)
            .ok_or_else(|| AppError::NotFound(format!("Unknown profile control: {control_id}")))?;
        let layer = local.as_mut().unwrap_or(&mut global);
        let previous = layer.get(control_id).cloned();
        if value.is_null() {
            layer.remove(control_id);
        } else {
            let value = validate(control, &value)?;
            if id == GLOBAL_PROFILE_ID && value == control.default {
                layer.remove(control_id);
            } else {
                layer.insert(control_id.to_owned(), value);
            }
            if let Some(reason) = reason(
                control_id,
                &context,
                &effective(&global, local.as_ref(), &definitions),
            ) {
                return Err(AppError::InvalidInput(reason));
            }
        }
        let layer = local.as_ref().unwrap_or(&global);
        let changed = layer.get(control_id) != previous.as_ref();
        if changed {
            save(id, layer)?;
        }
        let control = controls(id, &global, local.as_ref(), &context)
            .into_iter()
            .find(|c| c.id == control_id)
            .ok_or_else(|| AppError::NotFound(format!("Unknown profile control: {control_id}")))?;
        (control, changed)
    };
    discovery::update(id, discovery::update_profile);
    Ok(updated)
}

pub(super) fn reset(id: &str) -> AppResult<(Vec<Control>, bool)> {
    let runtime = runtime_for(id)?;
    let context = Context::for_runtime(&runtime);
    let result = {
        let _lock = PROFILE_LOCK.lock();
        let empty = Values::new();
        let global = if id == GLOBAL_PROFILE_ID {
            Values::new()
        } else {
            read(GLOBAL_PROFILE_ID)?
        };
        let changed = save(id, &empty)?;
        (
            controls(
                id,
                &global,
                (id != GLOBAL_PROFILE_ID).then_some(&empty),
                &context,
            ),
            changed,
        )
    };
    discovery::update(id, discovery::update_profile);
    Ok(result)
}

pub(super) struct LaunchPlan {
    pub env: Vec<EnvVar>,
    pub wrappers: Vec<Vec<String>>,
}

const INDICATOR_KEY: &str = "DXVK_NVAPI_SET_NGX_DEBUG_OPTIONS";

fn indicator_marker(id: &str, prefix: Option<&Path>) -> AppResult<PathBuf> {
    // Distinguish installations of the same app that use different prefixes.
    use sha2::{Digest, Sha256};
    use std::os::unix::ffi::OsStrExt;
    let key = format!(
        "{:x}",
        Sha256::digest(
            prefix
                .unwrap_or(Path::new(""))
                .canonicalize()
                .ok()
                .as_deref()
                .or(prefix)
                .unwrap_or(Path::new(""))
                .as_os_str()
                .as_bytes()
        )
    );
    let profile = profile_path(id)?;
    Ok(paths::cache_dir()
        .join("indicator")
        .join(profile.file_stem().unwrap_or_default())
        .join(key))
}

pub(super) fn note_indicator(id: &str, prefix: Option<&Path>, plan: &LaunchPlan) -> AppResult<()> {
    if plan
        .env
        .iter()
        .any(|env| env.key == INDICATOR_KEY && env.value.contains("DLSSIndicator=1024"))
    {
        files::atomic_write(&indicator_marker(id, prefix)?, b"enabled\n")?;
    }
    Ok(())
}

pub(super) fn launch_plan(
    id: &str,
    prefix: Option<&Path>,
    runtime: &GameRuntime,
) -> AppResult<LaunchPlan> {
    let (global, local) = {
        let _lock = PROFILE_LOCK.lock();
        layers(id)?
    };
    let context = Context::for_runtime(runtime);
    make_plan(
        &global,
        local.as_ref(),
        &context,
        indicator_marker(id, prefix)?.is_file(),
    )
}

fn make_plan(
    global: &Values,
    local: Option<&Values>,
    context: &Context,
    clear_indicator: bool,
) -> AppResult<LaunchPlan> {
    let definitions = definitions();
    let values = effective(global, local, &definitions);
    let mut env = BTreeMap::new();
    let mut wrappers = Vec::new();
    for control in &definitions {
        let id = control.id.as_str();
        if reason(id, context, &values).is_some() {
            continue;
        }
        let Some(value) = values.get(id) else {
            continue;
        };
        let value = validate(control, value)?;
        // Selecting Custom scale explicitly requires exporting the slider's default too.
        if value == control.default
            && id != "dlss.sr.scale"
            && !(id == "dlss.indicator" && context.dxvk && clear_indicator)
        {
            continue;
        }
        let mut set = |key: &str, value: String| {
            env.insert(
                key.to_owned(),
                EnvVar {
                    key: key.to_owned(),
                    value,
                    source_control: Some(control.id.clone()),
                },
            );
        };
        let text = || value.as_str().unwrap_or_default().to_owned();
        let number = || value.as_u64().map(|n| n.to_string()).unwrap_or_default();
        if let Some(key) = drs(id) {
            let val = match value {
                Value::Bool(_) => "on".to_owned(),
                Value::Number(_) => number(),
                _ => text(),
            };
            set(&format!("DXVK_NVAPI_DRS_{key}"), val);
            if id == "dlss.sr.mode" && value == "dlaa" {
                set("DXVK_NVAPI_DRS_NGX_DLAA_OVERRIDE", "dlaa_on".into());
            }
            continue;
        }
        match id {
            "dlss.ngxUpdater" => set("PROTON_ENABLE_NGX_UPDATER", "1".into()),
            "dlss.indicator" if context.dxvk => {
                let text = if value == true {
                    "DLSSIndicator=1024,DLSSGIndicator=2"
                } else {
                    "DLSSIndicator=0,DLSSGIndicator=0"
                };
                set(INDICATOR_KEY, text.into());
            }
            "dlss.indicator" => set("__NGX_SHOW_INDICATOR", "1024".into()),
            "nv.smoothMotion" => set("NVPRESENT_ENABLE_SMOOTH_MOTION", "1".into()),
            "nv.reflex" => set("DXVK_NVAPI_VKREFLEX", "1".into()),
            "nv.shaderCacheSize" => set(
                "__GL_SHADER_DISK_CACHE_SIZE",
                (value.as_u64().unwrap_or_default() * 1024_u64.pow(3)).to_string(),
            ),
            "perf.fpsLimit" => {
                set("DXVK_FRAME_RATE", number());
                set("VKD3D_FRAME_RATE", number());
            }
            "wrap.gamemode" => wrappers.push(vec!["gamemoderun".into()]),
            "wrap.mangohud" => wrappers.push(vec!["mangohud".into()]),
            "wrap.gamescope" => {
                let mut args = vec!["gamescope".into()];
                if let Some(text) = values.get("wrap.gamescopeArgs").and_then(Value::as_str) {
                    args.extend(parse_args(text, "Gamescope arguments")?);
                }
                args.push("--".into());
                wrappers.insert(0, args);
            }
            "proton.hdr" => {
                set("PROTON_ENABLE_HDR", "1".into());
                set("DXVK_HDR", "1".into());
            }
            "proton.wayland" => set("PROTON_ENABLE_WAYLAND", "1".into()),
            "proton.ntsync" => set("PROTON_USE_NTSYNC", "1".into()),
            "proton.log" => set("PROTON_LOG", "1".into()),
            "env.custom" => {
                for (key, value) in custom_env(&text())? {
                    set(&key, value);
                }
            }
            _ => {}
        }
    }
    Ok(LaunchPlan {
        env: env.into_values().collect(),
        wrappers,
    })
}

fn drs(id: &str) -> Option<&'static str> {
    match id {
        "dlss.sr.override" => Some("NGX_DLSS_SR_OVERRIDE"),
        "dlss.sr.preset" => Some("NGX_DLSS_SR_OVERRIDE_RENDER_PRESET_SELECTION"),
        "dlss.sr.mode" => Some("NGX_DLSS_SR_MODE"),
        "dlss.sr.scale" => Some("NGX_DLSS_SR_OVERRIDE_SCALING_RATIO"),
        "dlss.rr.override" => Some("NGX_DLSS_RR_OVERRIDE"),
        "dlss.rr.preset" => Some("NGX_DLSS_RR_OVERRIDE_RENDER_PRESET_SELECTION"),
        "dlss.rr.mode" => Some("NGX_DLSS_RR_MODE"),
        "dlss.fg.override" => Some("NGX_DLSS_FG_OVERRIDE"),
        "dlss.fg.preset" => Some("NGX_DLSS_FG_OVERRIDE_RENDER_PRESET_SELECTION"),
        "dlss.fg.multiFrame" => Some("NGX_DLSSG_MULTI_FRAME_COUNT"),
        "dlss.fg.mode" => Some("NGX_DLSSG_MODE"),
        "dlss.fg.dynamicTarget" => Some("NGX_DLSSG_DYNAMIC_TARGET_FRAME_RATE"),
        "dlss.streamline" => Some("SL_DLSS_OVERRIDE"),
        _ => None,
    }
}

pub(super) fn preview(id: &str) -> AppResult<LaunchPreview> {
    let (runtime, prefix) = if id == GLOBAL_PROFILE_ID {
        (GameRuntime::Unknown, None)
    } else {
        let game = find_game(id)?;
        (game.runtime, game.prefix_dir)
    };
    let plan = launch_plan(id, prefix.as_deref().map(Path::new), &runtime)?;
    let wrappers = plan
        .wrappers
        .iter()
        .map(|args| shlex::try_join(args.iter().map(String::as_str)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| AppError::InvalidInput(error.to_string()))?;
    Ok(LaunchPreview {
        env: plan.env,
        wrappers,
        steam_launch_options: format!("{} %command%", launcher::wrapper_word()?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_files_use_redirected_home() {
        const CHILD: &str = "NV_CONTROL_PROFILE_TEST_CHILD";
        if std::env::var_os(CHILD).is_some() {
            let id = "steam:1234567";
            let game = Values::from([("dlss.indicator".into(), json!(false))]);
            let global = Values::from([("dlss.indicator".into(), json!(true))]);
            assert!(save(GLOBAL_PROFILE_ID, &global).unwrap());
            assert!(save(id, &game).unwrap());
            let profile_dir =
                PathBuf::from(std::env::var_os("NV_CONTROL_HOME").unwrap()).join("config/profiles");
            assert!(profile_dir.join("global.toml").is_file());
            assert!(profile_dir.join("steam_1234567.toml").is_file());

            let (loaded_global, loaded_game) = layers(id).unwrap();
            assert_eq!(loaded_global, global);
            assert_eq!(loaded_game.as_ref(), Some(&game));
            assert!(save(id, &Values::new()).unwrap());
            assert!(read(id).unwrap().is_empty());
            return;
        }

        let dir = tempfile::tempdir().unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("games::profiles::tests::profile_files_use_redirected_home")
            .env("NV_CONTROL_HOME", dir.path())
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
    }

    #[test]
    fn merges_wrappers_environment_and_native_availability() {
        let global = Values::from([
            ("dlss.sr.override".into(), json!(true)),
            ("dlss.sr.mode".into(), json!("dlaa")),
            ("dlss.indicator".into(), json!(true)),
            ("wrap.gamemode".into(), json!(true)),
            ("wrap.gamescope".into(), json!(true)),
            (
                "wrap.gamescopeArgs".into(),
                json!("-W 2560 --expose-wayland"),
            ),
        ]);
        let local = Values::from([
            ("dlss.sr.mode".into(), json!("custom")),
            ("dlss.indicator".into(), json!(false)),
            ("dlss.fg.multiFrame".into(), json!(4)),
            ("env.custom".into(), json!("KEY='value with spaces' EMPTY=")),
        ]);
        let mut context = Context {
            dxvk: true,
            proton: true,
            rtx50: false,
            tools: ["gamemoderun", "gamescope"].into(),
        };
        let plan = make_plan(&global, Some(&local), &context, true).unwrap();
        let env = |key: &str| {
            plan.env
                .iter()
                .find(|env| env.key == key)
                .map(|env| env.value.as_str())
        };
        assert_eq!(env("DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE"), Some("on"));
        assert_eq!(
            env("DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE_SCALING_RATIO"),
            Some("67")
        );
        assert_eq!(env("DXVK_NVAPI_DRS_NGX_DLSSG_MULTI_FRAME_COUNT"), None);
        assert_eq!(env(INDICATOR_KEY), Some("DLSSIndicator=0,DLSSGIndicator=0"));
        assert_eq!(env("KEY"), Some("value with spaces"));
        assert_eq!(env("EMPTY"), Some(""));
        assert_eq!(
            plan.wrappers,
            [
                ["gamescope", "-W", "2560", "--expose-wayland", "--"].to_vec(),
                ["gamemoderun"].to_vec()
            ]
        );
        let shown = controls("steam:1174180", &global, Some(&local), &context);
        assert!(shown.iter().any(|control| control.id == "dlss.sr.override"
            && control.inherited
            && control.value.is_null()));
        context.dxvk = false;
        context.proton = false;
        let native = make_plan(&global, None, &context, false).unwrap();
        assert_eq!(native.env.len(), 1);
        assert_eq!(native.env[0].key, "__NGX_SHOW_INDICATOR");
        assert!(custom_env("KEY='unterminated").is_err());
    }
}
