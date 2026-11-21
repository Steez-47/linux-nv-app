//! Format-preserving config parsers/editors.
//!
//! Every format exposes the same two operations on the *text* of a file:
//! `parse` (flatten into [`ConfigEntry`]s) and `apply_edits` (change existing — or, for
//! INI/CFG, append — values while leaving every other byte untouched).
//!
//! Flattening conventions (section / key):
//!
//! * **INI**: section = `[Section]` name (empty before the first header), key = key as written.
//! * **CFG**: section empty, key = command (`bind F1` style for bind/alias), value = argument.
//! * **VDF**: section = `/`-joined ancestor block keys, key = the pair's key.
//! * **JSON**: section = `/`-joined path of ancestor keys/array indices (RFC 6901 escaping of `~`
//!   and `/`), key = last key or array index. Only scalars are entries.
//! * **XML**: root element name omitted; section = `/`-joined ancestor element names (repeated
//!   siblings get `name[n]`, 1-based). A leaf `<tag value="x"/>` becomes key `tag` value `x`; a
//!   leaf `<tag>text</tag>` becomes key `tag` value `text`; other attributes become `tag@attr`
//!   (or `@attr` for container/root elements). Unity `<pref name="K">v</pref>` becomes key `K`.

pub mod cfg;
pub mod ini;
pub mod json;
pub mod vdf;
pub mod xml;

use crate::error::{AppError, AppResult};
use crate::models::{ConfigEdit, ConfigEntry, ConfigFormat};
use std::path::Path;

pub const MAX_ENTRIES: usize = 20_000;

pub fn parse(format: ConfigFormat, text: &str) -> AppResult<Vec<ConfigEntry>> {
    match format {
        ConfigFormat::Ini => Ok(ini::parse(text)),
        ConfigFormat::Cfg => Ok(cfg::parse(text)),
        ConfigFormat::Vdf => vdf::parse(text),
        ConfigFormat::Json => json::parse(text),
        ConfigFormat::Xml => xml::parse(text),
        ConfigFormat::Unknown => Err(AppError::Unsupported("unsupported config file format".into())),
    }
}

pub fn apply_edits(format: ConfigFormat, text: &str, edits: &[ConfigEdit]) -> AppResult<String> {
    match format {
        ConfigFormat::Ini => ini::apply_edits(text, edits),
        ConfigFormat::Cfg => cfg::apply_edits(text, edits),
        ConfigFormat::Vdf => vdf::apply_edits(text, edits),
        ConfigFormat::Json => json::apply_edits(text, edits),
        ConfigFormat::Xml => xml::apply_edits(text, edits),
        ConfigFormat::Unknown => Err(AppError::Unsupported("unsupported config file format".into())),
    }
}

pub fn infer_type(value: &str) -> &'static str {
    let v = value.trim();
    if v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("false") {
        "bool"
    } else if v.parse::<i64>().is_ok() {
        "int"
    } else if (v.contains('.') || v.contains('e') || v.contains('E')) && v.parse::<f64>().is_ok() {
        "float"
    } else {
        "string"
    }
}

pub fn entry(section: &str, key: &str, value: &str) -> ConfigEntry {
    ConfigEntry {
        section: section.to_string(),
        key: key.to_string(),
        value: value.to_string(),
        value_type: infer_type(value).to_string(),
    }
}

/// Dominant line ending of `text` ("\r\n" if any CRLF is present).
pub fn eol_of(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

/// Splits into `(start, end_without_terminator, end_with_terminator)` lines.
pub fn lines(text: &str) -> Vec<(usize, usize, usize)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    while start < b.len() {
        let mut i = start;
        while i < b.len() && b[i] != b'\n' {
            i += 1;
        }
        let term_end = if i < b.len() { i + 1 } else { i };
        let mut end = i;
        if end > start && b[end - 1] == b'\r' {
            end -= 1;
        }
        out.push((start, end, term_end));
        start = term_end;
    }
    out
}

/// Heuristic format detection from file name + content, `Unknown` if not a supported config.
pub fn detect(path: &Path, text: &str) -> ConfigFormat {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let t = text.trim_start();
    match ext.as_str() {
        "ini" => ConfigFormat::Ini,
        "xml" => ConfigFormat::Xml,
        "json" => ConfigFormat::Json,
        "vdf" => ConfigFormat::Vdf,
        "cfg" | "conf" => {
            if looks_like_ini(text) {
                ConfigFormat::Ini
            } else if looks_like_vdf(t) {
                ConfigFormat::Vdf
            } else if looks_like_cfg(text) {
                ConfigFormat::Cfg
            } else {
                ConfigFormat::Unknown
            }
        }
        "txt" => {
            if looks_like_vdf(t) {
                ConfigFormat::Vdf
            } else if t.starts_with('{') && json::parse(text).is_ok() {
                ConfigFormat::Json
            } else if looks_like_ini(text) {
                ConfigFormat::Ini
            } else {
                ConfigFormat::Unknown
            }
        }
        "" if name == "prefs" && t.starts_with('<') => ConfigFormat::Xml,
        _ => ConfigFormat::Unknown,
    }
}

fn content_lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with(';') && !l.starts_with('#') && !l.starts_with("//"))
        .take(400)
        .collect()
}

pub fn looks_like_ini(text: &str) -> bool {
    let ls = content_lines(text);
    if ls.is_empty() {
        return false;
    }
    let kv = ls.iter().filter(|l| l.contains('=') && !l.starts_with('[') && !l.starts_with('{')).count();
    let sections = ls.iter().filter(|l| l.starts_with('[') && l.ends_with(']')).count();
    kv * 10 >= ls.len().saturating_sub(sections) * 7 && kv > 0
}

pub fn looks_like_vdf(t: &str) -> bool {
    let mut it = t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//"));
    let first = it.next().unwrap_or("");
    let second = it.next().unwrap_or("");
    let quoted_only = first.starts_with('"') && first.matches('"').count() == 2 && first.ends_with('"');
    (quoted_only && second == "{") || (first.starts_with('"') && first.ends_with('{') && first.matches('"').count() == 2)
}

pub fn looks_like_cfg(text: &str) -> bool {
    let ls = content_lines(text);
    if ls.is_empty() {
        return false;
    }
    let ok = ls
        .iter()
        .filter(|l| {
            let first = l.split_whitespace().next().unwrap_or("");
            !first.is_empty() && first.chars().all(|c| c.is_ascii_alphanumeric() || "_.+-$".contains(c)) && l.len() > first.len()
        })
        .count();
    ok * 10 >= ls.len() * 7
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_types() {
        assert_eq!(infer_type("True"), "bool");
        assert_eq!(infer_type("12"), "int");
        assert_eq!(infer_type("0.5"), "float");
        assert_eq!(infer_type("kSettingLevel_High"), "string");
        assert_eq!(infer_type("2560x1440"), "string");
    }

    #[test]
    fn detects() {
        assert_eq!(detect(Path::new("a/options.txt"), "volume = 0.1\nres = 3\n"), ConfigFormat::Ini);
        assert_eq!(detect(Path::new("a/cs2_video.txt"), "\"video.cfg\"\n{\n\t\"a\" \"1\"\n}\n"), ConfigFormat::Vdf);
        assert_eq!(detect(Path::new("a/autoexec.cfg"), "bind F1 \"x\"\nsv_cheats 1\n"), ConfigFormat::Cfg);
        assert_eq!(detect(Path::new("a/notes.txt"), "just some words here\nand more\n"), ConfigFormat::Unknown);
        assert_eq!(detect(Path::new("x/prefs"), "<unity_prefs>"), ConfigFormat::Xml);
        assert_eq!(detect(Path::new("x/prefs"), "garbage"), ConfigFormat::Unknown);
    }
}
