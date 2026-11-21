//! Curated per-game descriptors (`known/*.json`): friendly [`Control`]s mapped to config
//! file keys, value transforms and presets. Descriptors only ever edit keys that already
//! exist in the file (unless a control sets `create`), so a wrong key can never corrupt a
//! config — the control just shows as unavailable.

use super::locate::{self, Env};
use super::store;
use crate::error::{AppError, AppResult};
use crate::models::{ApplyTiming, ConfigEdit, ConfigEntry, ConfigFormat, Control, ControlKind, Game, SelectOption};
use once_cell::sync::Lazy;
use regex::Regex;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

const MISSING_FILE: &str = "Launch the game once to create its settings file";
const MISSING_KEY: &str = "This option is not in the settings file yet — change any setting once in the game's own menu to create it";

// ───────────────────────────── descriptor schema ─────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Descriptor {
    pub id: String,
    pub name: String,
    /// "verified" (checked against a real file), "high", or "medium" (from documentation/memory).
    #[serde(default)]
    pub confidence: String,
    #[serde(default)]
    pub notes: String,
    #[serde(rename = "match")]
    pub matcher: Matcher,
    pub files: BTreeMap<String, FileSpec>,
    pub controls: Vec<ControlSpec>,
    #[serde(default)]
    pub presets: Vec<PresetSpec>,
    #[serde(skip)]
    name_re: Option<Regex>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Matcher {
    pub app_ids: Vec<String>,
    pub name_regex: Option<String>,
    /// Match if any of these locations exists (e.g. generic Unreal Engine).
    pub any_file: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileSpec {
    /// "ini" | "xml" | "json" | "cfg" | "vdf"; detected from content when omitted.
    pub format: Option<String>,
    /// `root:relative/glob` locations, first location that exists wins (newest file within it).
    pub locations: Vec<String>,
    pub missing_hint: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TargetSpec {
    pub file: String,
    /// Exact section name, or `re:<regex>` to match any section by pattern.
    #[serde(default)]
    pub section: String,
    pub key: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlSpec {
    pub id: String,
    pub label: String,
    pub description: Option<String>,
    pub group: String,
    #[serde(default)]
    pub advanced: bool,
    pub kind: KindSpec,
    pub default: Value,
    /// Primary target(s). Several targets form a composite value split/joined by `join`.
    pub targets: Vec<TargetSpec>,
    #[serde(default = "default_join")]
    pub join: String,
    /// Extra targets written with the same value but never read, skipped when absent.
    #[serde(default)]
    pub also: Vec<TargetSpec>,
    /// Append the key if missing (INI/CFG only).
    #[serde(default)]
    pub create: bool,
}

fn default_join() -> String {
    "x".into()
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum KindSpec {
    #[serde(rename_all = "camelCase")]
    Toggle { true_raw: Option<String>, false_raw: Option<String> },
    #[serde(rename_all = "camelCase")]
    Slider { min: f64, max: f64, step: f64, unit: Option<String>, decimals: Option<u32>, scale: Option<f64> },
    Select { options: Vec<OptSpec> },
    #[serde(rename_all = "camelCase")]
    Text { placeholder: Option<String> },
}

#[derive(Debug, Deserialize)]
pub struct OptSpec {
    pub value: Value,
    pub label: String,
    pub description: Option<String>,
    /// Raw text in the file; defaults to the stringified value.
    pub raw: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PresetSpec {
    pub name: String,
    /// control id (without the `game.<descriptor>.` prefix) → value
    pub values: BTreeMap<String, Value>,
}

impl OptSpec {
    fn raw_text(&self) -> String {
        self.raw.clone().unwrap_or_else(|| value_text(&self.value))
    }
}

fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}

// ──────────────────────────────── registry ────────────────────────────────

const SOURCES: &[(&str, &str)] = &[
    ("rdr2", include_str!("known/rdr2.json")),
    ("rocketleague", include_str!("known/rocketleague.json")),
    ("trackmania", include_str!("known/trackmania.json")),
    ("farmer", include_str!("known/farmer.json")),
    ("minimotorways", include_str!("known/minimotorways.json")),
    ("bethesda-creation", include_str!("known/bethesda.json")),
    ("ue", include_str!("known/unreal.json")),
];

static DESCRIPTORS: Lazy<Vec<Descriptor>> = Lazy::new(|| {
    SOURCES
        .iter()
        .filter_map(|(name, src)| match parse_descriptor(src) {
            Ok(d) => Some(d),
            Err(e) => {
                log::error!("invalid game settings descriptor {name}: {e}");
                None
            }
        })
        .collect()
});

pub fn parse_descriptor(src: &str) -> Result<Descriptor, String> {
    let mut d: Descriptor = serde_json::from_str(src).map_err(|e| e.to_string())?;
    if let Some(re) = &d.matcher.name_regex {
        d.name_re = Some(Regex::new(&format!("(?i){re}")).map_err(|e| format!("bad nameRegex: {e}"))?);
    }
    for c in &d.controls {
        for t in c.targets.iter().chain(&c.also) {
            if !d.files.contains_key(&t.file) {
                return Err(format!("control {} references unknown file {}", c.id, t.file));
            }
            if let Some(p) = t.section.strip_prefix("re:") {
                Regex::new(p).map_err(|e| format!("control {}: bad section regex: {e}", c.id))?;
            }
        }
        if c.targets.is_empty() {
            return Err(format!("control {} has no targets", c.id));
        }
    }
    for p in &d.presets {
        for k in p.values.keys() {
            if !d.controls.iter().any(|c| &c.id == k) {
                return Err(format!("preset {} references unknown control {k}", p.name));
            }
        }
    }
    Ok(d)
}

pub fn all_descriptors() -> &'static [Descriptor] {
    &DESCRIPTORS
}

fn static_match(d: &Descriptor, app_id: Option<&str>, name: &str) -> bool {
    app_id.is_some_and(|a| d.matcher.app_ids.iter().any(|x| x == a)) || d.name_re.as_ref().is_some_and(|re| re.is_match(name))
}

/// Cheap check used by the games module (no filesystem access): matches by Steam app id or
/// name only. Generic descriptors that need file detection (Unreal) need [`has_known_settings_for`].
pub fn has_known_settings(app_id: Option<&str>, name: &str) -> bool {
    all_descriptors().iter().any(|d| static_match(d, app_id, name))
}

/// Full check including file-based matching (generic Unreal Engine descriptor).
pub fn has_known_settings_for(game: &Game, env: &Env) -> bool {
    !descriptors_for(game, env).is_empty()
}

pub fn descriptors_for(game: &Game, env: &Env) -> Vec<&'static Descriptor> {
    all_descriptors()
        .iter()
        .filter(|d| {
            static_match(d, game.app_id.as_deref(), &game.name)
                || d.matcher.any_file.iter().any(|l| !locate::expand_location(l, game, env).is_empty())
        })
        .collect()
}

// ───────────────────────────── file/state loading ─────────────────────────────

pub struct Located {
    pub path: PathBuf,
    pub format: ConfigFormat,
}

fn format_from_name(s: &str) -> Option<ConfigFormat> {
    Some(match s {
        "ini" => ConfigFormat::Ini,
        "xml" => ConfigFormat::Xml,
        "json" => ConfigFormat::Json,
        "cfg" => ConfigFormat::Cfg,
        "vdf" => ConfigFormat::Vdf,
        _ => return None,
    })
}

pub fn locate_file(spec: &FileSpec, game: &Game, env: &Env) -> Option<Located> {
    for loc in &spec.locations {
        let mut hits: Vec<PathBuf> = locate::expand_location(loc, game, env).into_iter().filter(|p| p.is_file()).collect();
        if hits.is_empty() {
            continue;
        }
        hits.sort_by_key(|p| std::cmp::Reverse(locate::mtime_secs(p)));
        let path = hits.remove(0);
        let format = spec.format.as_deref().and_then(format_from_name).or_else(|| {
            let tf = super::backup::read_text(&path).ok()?;
            Some(super::formats::detect(&path, &tf.text)).filter(|f| *f != ConfigFormat::Unknown)
        })?;
        return Some(Located { path, format });
    }
    None
}

/// All descriptor-referenced files that currently exist (for discovery's `known` flag).
pub fn known_files(game: &Game, env: &Env) -> Vec<PathBuf> {
    descriptors_for(game, env)
        .into_iter()
        .flat_map(|d| d.files.values().filter_map(|f| locate_file(f, game, env)).map(|l| l.path))
        .collect()
}

struct Loaded {
    located: Located,
    entries: Vec<ConfigEntry>,
}

type FileCache = HashMap<String, Option<Loaded>>;

fn load<'a>(cache: &'a mut FileCache, d: &Descriptor, file: &str, game: &Game, env: &Env) -> Option<&'a Loaded> {
    cache
        .entry(file.to_string())
        .or_insert_with(|| {
            let spec = d.files.get(file)?;
            let located = locate_file(spec, game, env)?;
            let entries = store::read_entries(&located.path, located.format).ok()?;
            Some(Loaded { located, entries })
        })
        .as_ref()
}

/// Finds every entry matching the target (handles `re:` sections and case-insensitive keys).
fn find_entries<'a>(entries: &'a [ConfigEntry], t: &TargetSpec, format: ConfigFormat) -> Vec<&'a ConfigEntry> {
    let sec_ok = |s: &str| match t.section.strip_prefix("re:") {
        Some(p) => Regex::new(p).map(|r| r.is_match(s)).unwrap_or(false),
        None => s == t.section || (format == ConfigFormat::Ini && s.eq_ignore_ascii_case(&t.section)),
    };
    let exact: Vec<_> = entries.iter().filter(|e| sec_ok(&e.section) && e.key == t.key).collect();
    if !exact.is_empty() {
        return exact;
    }
    if matches!(format, ConfigFormat::Ini | ConfigFormat::Cfg | ConfigFormat::Vdf) {
        return entries.iter().filter(|e| sec_ok(&e.section) && e.key.eq_ignore_ascii_case(&t.key)).collect();
    }
    vec![]
}

// ───────────────────────────── value transforms ─────────────────────────────

fn control_kind(k: &KindSpec) -> ControlKind {
    match k {
        KindSpec::Toggle { .. } => ControlKind::Toggle,
        KindSpec::Slider { min, max, step, unit, .. } => ControlKind::Slider { min: *min, max: *max, step: *step, unit: unit.clone() },
        KindSpec::Select { options } => ControlKind::Select {
            options: options
                .iter()
                .map(|o| SelectOption { value: o.value.clone(), label: o.label.clone(), description: o.description.clone() })
                .collect(),
        },
        KindSpec::Text { placeholder } => ControlKind::Text { placeholder: placeholder.clone() },
    }
}

fn truthy(raw: &str, true_raw: &str) -> bool {
    let r = raw.trim();
    r.eq_ignore_ascii_case(true_raw) || matches!(r.to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on" | "enabled")
}

/// raw file text → control value.
fn raw_to_value(kind: &KindSpec, raw: &str, spec_default: &Value) -> (Value, Option<SelectOption>) {
    match kind {
        KindSpec::Toggle { true_raw, .. } => (Value::Bool(truthy(raw, true_raw.as_deref().unwrap_or("true"))), None),
        KindSpec::Slider { scale, .. } => match raw.trim().parse::<f64>() {
            Ok(f) => {
                let v = ((f / scale.unwrap_or(1.0)) * 1e6).round() / 1e6;
                (if v.fract() == 0.0 && v.abs() < 1e15 { json!(v as i64) } else { json!(v) }, None)
            }
            Err(_) => (spec_default.clone(), None),
        },
        KindSpec::Select { options } => {
            let r = raw.trim();
            if let Some(o) = options.iter().find(|o| o.raw_text().eq_ignore_ascii_case(r)) {
                return (o.value.clone(), None);
            }
            // Numeric-equal fallback ("1.000000" vs "1").
            if let Ok(rf) = r.parse::<f64>()
                && let Some(o) = options.iter().find(|o| o.raw_text().parse::<f64>().is_ok_and(|x| (x - rf).abs() < 1e-9))
            {
                return (o.value.clone(), None);
            }
            let v = Value::String(r.to_string());
            (v.clone(), Some(SelectOption { value: v, label: format!("{r} (custom)"), description: Some("Value currently in the file; not a standard option".into()) }))
        }
        KindSpec::Text { .. } => (Value::String(raw.to_string()), None),
    }
}

fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// control value → raw file text (validating against the control definition).
fn value_to_raw(kind: &KindSpec, v: &Value, id: &str) -> AppResult<String> {
    let bad = |what: &str| AppError::InvalidInput(format!("invalid value for {id}: expected {what}"));
    match kind {
        KindSpec::Toggle { true_raw, false_raw } => {
            let b = match v {
                Value::Bool(b) => *b,
                _ => return Err(bad("true or false")),
            };
            Ok(if b { true_raw.clone().unwrap_or_else(|| "true".into()) } else { false_raw.clone().unwrap_or_else(|| "false".into()) })
        }
        KindSpec::Slider { min, max, decimals, scale, .. } => {
            let f = num(v).ok_or_else(|| bad("a number"))?;
            if !f.is_finite() || f < *min - 1e-9 || f > *max + 1e-9 {
                return Err(AppError::InvalidInput(format!("invalid value for {id}: must be between {min} and {max}")));
            }
            let f = f * scale.unwrap_or(1.0);
            Ok(match decimals {
                Some(d) => format!("{f:.*}", *d as usize),
                None if f.fract() == 0.0 => format!("{}", f as i64),
                None => format!("{f}"),
            })
        }
        KindSpec::Select { options } => options
            .iter()
            .find(|o| &o.value == v || (num(&o.value).is_some() && num(&o.value) == num(v)) || matches!((&o.value, v), (Value::String(a), Value::String(b)) if a.eq_ignore_ascii_case(b)))
            .map(|o| o.raw_text())
            .ok_or_else(|| AppError::InvalidInput(format!("invalid value for {id}: not one of the available options"))),
        KindSpec::Text { .. } => match v {
            Value::String(s) if !s.contains('\n') => Ok(s.clone()),
            _ => Err(bad("a single-line string")),
        },
    }
}

// ─────────────────────────────── building controls ───────────────────────────────

pub fn control_id(d: &Descriptor, c: &ControlSpec) -> String {
    format!("game.{}.{}", d.id, c.id)
}

fn read_raw(c: &ControlSpec, loaded: &Loaded) -> Option<String> {
    let mut parts = Vec::new();
    for t in &c.targets {
        let hits = find_entries(&loaded.entries, t, loaded.located.format);
        parts.push(hits.first()?.value.clone());
    }
    Some(parts.join(&c.join))
}

fn build_control(d: &Descriptor, c: &ControlSpec, cache: &mut FileCache, game: &Game, env: &Env) -> Control {
    let mut kind = control_kind(&c.kind);
    let mut value = c.default.clone();
    let mut reason: Option<String> = None;
    // All targets of a control live in the same file in every descriptor; check each anyway.
    let file = &c.targets[0].file;
    match load(cache, d, file, game, env) {
        None => {
            reason = Some(d.files.get(file).and_then(|f| f.missing_hint.clone()).unwrap_or_else(|| MISSING_FILE.into()));
        }
        Some(loaded) => match read_raw(c, loaded) {
            None => reason = Some(MISSING_KEY.into()),
            Some(raw) => {
                let (v, extra) = raw_to_value(&c.kind, &raw, &c.default);
                value = v;
                if let (Some(opt), ControlKind::Select { options }) = (extra, &mut kind) {
                    options.push(opt);
                }
            }
        },
    }
    Control {
        id: control_id(d, c),
        label: c.label.clone(),
        description: c.description.clone(),
        group: c.group.clone(),
        kind,
        value,
        default: c.default.clone(),
        available: reason.is_none(),
        unavailable_reason: reason,
        requires_privilege: false,
        apply_timing: ApplyTiming::Restart,
        inherited: false,
        advanced: c.advanced,
    }
}

pub fn game_controls(game: &Game, env: &Env) -> Vec<Control> {
    let mut cache = FileCache::new();
    let mut out = Vec::new();
    for d in descriptors_for(game, env) {
        for c in &d.controls {
            out.push(build_control(d, c, &mut cache, game, env));
        }
    }
    out
}

// ─────────────────────────────────── writing ───────────────────────────────────

/// Per-file pending edits.
type Pending = BTreeMap<String, (Located, Vec<ConfigEdit>)>;

/// Collects edits for one or more controls, then writes each touched file once.
struct Run<'a> {
    game: &'a Game,
    env: &'a Env,
    cache: FileCache,
    pending: Pending,
}

impl<'a> Run<'a> {
    fn new(game: &'a Game, env: &'a Env) -> Self {
        Run { game, env, cache: FileCache::new(), pending: Pending::new() }
    }

    /// Queues the edits for `c = value`. `strict`: error if the file/key is missing; otherwise
    /// returns Ok(false) so presets can skip unavailable controls.
    fn queue(&mut self, d: &Descriptor, c: &ControlSpec, value: &Value, strict: bool) -> AppResult<bool> {
        let raw = value_to_raw(&c.kind, value, &c.id)?;
        let file = c.targets[0].file.clone();
        let Some(loaded) = load(&mut self.cache, d, &file, self.game, self.env) else {
            return if strict { Err(AppError::NotFound(format!("{MISSING_FILE}."))) } else { Ok(false) };
        };
        let parts: Vec<String> = if c.targets.len() > 1 {
            let p: Vec<String> = raw.split(c.join.as_str()).map(|s| s.to_string()).collect();
            if p.len() != c.targets.len() {
                return Err(AppError::InvalidInput(format!(
                    "invalid value for {}: expected {} parts separated by '{}'",
                    c.id,
                    c.targets.len(),
                    c.join
                )));
            }
            p
        } else {
            vec![raw]
        };
        let mut edits: Vec<ConfigEdit> = Vec::new();
        for (t, part) in c.targets.iter().zip(&parts) {
            let hits = find_entries(&loaded.entries, t, loaded.located.format);
            if hits.is_empty() {
                if c.create && !t.section.starts_with("re:") && matches!(loaded.located.format, ConfigFormat::Ini | ConfigFormat::Cfg) {
                    edits.push(ConfigEdit { section: t.section.clone(), key: t.key.clone(), value: part.clone() });
                    continue;
                }
                return if strict { Err(AppError::NotFound(MISSING_KEY.into())) } else { Ok(false) };
            }
            let mut seen = std::collections::HashSet::new();
            for h in hits {
                if seen.insert((h.section.clone(), h.key.clone())) {
                    edits.push(ConfigEdit { section: h.section.clone(), key: h.key.clone(), value: part.clone() });
                }
            }
        }
        // Secondary targets (e.g. "last confirmed" resolution in Unreal): best effort.
        for (i, t) in c.also.iter().enumerate() {
            let tpart = parts[i % parts.len()].clone();
            for h in find_entries(&loaded.entries, t, loaded.located.format) {
                edits.push(ConfigEdit { section: h.section.clone(), key: h.key.clone(), value: tpart.clone() });
            }
        }
        let located = Located { path: loaded.located.path.clone(), format: loaded.located.format };
        self.pending.entry(file).or_insert_with(|| (located, Vec::new())).1.extend(edits);
        Ok(true)
    }

    fn flush(self) -> AppResult<()> {
        for (_, (loc, edits)) in self.pending {
            store::write_edits(&loc.path, loc.format, &edits)?;
        }
        Ok(())
    }
}

fn find_control(game: &Game, env: &Env, id: &str) -> AppResult<(&'static Descriptor, &'static ControlSpec)> {
    for d in descriptors_for(game, env) {
        if let Some(c) = d.controls.iter().find(|c| control_id(d, c) == id) {
            return Ok((d, c));
        }
    }
    Err(AppError::NotFound(format!("unknown setting '{id}' for {}", game.name)))
}

pub fn set_setting(game: &Game, env: &Env, id: &str, value: &Value) -> AppResult<Control> {
    let (d, c) = find_control(game, env, id)?;
    let mut run = Run::new(game, env);
    run.queue(d, c, value, true)?;
    run.flush()?;
    let mut fresh = FileCache::new();
    Ok(build_control(d, c, &mut fresh, game, env))
}

pub fn preset_names(game: &Game, env: &Env) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for d in descriptors_for(game, env) {
        for p in &d.presets {
            if !names.contains(&p.name) {
                names.push(p.name.clone());
            }
        }
    }
    names
}

pub fn apply_preset(game: &Game, env: &Env, preset: &str) -> AppResult<Vec<Control>> {
    let mut run = Run::new(game, env);
    let mut found = false;
    let mut applied = 0;
    for d in descriptors_for(game, env) {
        let Some(p) = d.presets.iter().find(|p| p.name.eq_ignore_ascii_case(preset)) else { continue };
        found = true;
        for (cid, v) in &p.values {
            let c = d.controls.iter().find(|c| &c.id == cid).expect("validated at load");
            if run.queue(d, c, v, false)? {
                applied += 1;
            }
        }
    }
    if !found {
        return Err(AppError::NotFound(format!("unknown preset '{preset}'")));
    }
    if applied == 0 {
        return Err(AppError::NotFound(MISSING_FILE.into()));
    }
    run.flush()?;
    Ok(game_controls(game, env))
}

#[cfg(test)]
mod schema_tests {
    use super::*;

    #[test]
    fn all_embedded_descriptors_parse() {
        for (name, src) in SOURCES {
            let d = parse_descriptor(src).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(!d.controls.is_empty(), "{name}");
            let mut ids = std::collections::HashSet::new();
            for c in &d.controls {
                assert!(ids.insert(&c.id), "{name}: duplicate control id {}", c.id);
                assert!(c.targets.len() <= 2);
                // defaults must be representable
                value_to_raw(&c.kind, &c.default, &c.id).unwrap_or_else(|e| panic!("{name}/{}: default invalid: {e}", c.id));
            }
            for p in &d.presets {
                for (cid, v) in &p.values {
                    let c = d.controls.iter().find(|c| &c.id == cid).unwrap();
                    value_to_raw(&c.kind, v, cid).unwrap_or_else(|e| panic!("{name}: preset {} {cid}: {e}", p.name));
                }
            }
        }
        assert_eq!(all_descriptors().len(), SOURCES.len());
    }
}
