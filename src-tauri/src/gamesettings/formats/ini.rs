//! Line-based INI editor (also used for `key = value` text files such as Unity/Godot options).
//!
//! * Comments (`;` / `#`), blank lines, ordering, whitespace around `=` and CRLF/LF endings are
//!   left byte-for-byte untouched; only the value span of an edited key changes.
//! * Duplicate keys are all listed by `parse`; edits target the **last** occurrence in the
//!   section (that is the one engines such as Unreal use).
//! * Missing keys are appended to their section (the section is created if needed).

use super::{entry, eol_of, lines};
use crate::error::{AppError, AppResult};
use crate::models::{ConfigEdit, ConfigEntry};

#[derive(Debug)]
enum Item {
    Section,
    KeyVal { section: String, key: String, val: (usize, usize), line_end: usize },
}

fn scan(text: &str) -> Vec<Item> {
    let mut items = Vec::new();
    let mut section = String::new();
    for (start, end, term_end) in lines(text) {
        let line = &text[start..end];
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[')
            && let Some(close) = trimmed.find(']')
        {
            section = trimmed[1..close].to_string();
            items.push(Item::Section);
            continue;
        }
        let Some(eq) = line.find('=') else { continue };
        let key = line[..eq].trim();
        if key.is_empty() {
            continue;
        }
        let after = &line[eq + 1..];
        let lead = after.len() - after.trim_start_matches([' ', '\t']).len();
        let vstart = start + eq + 1 + lead;
        let vend = (start + line.trim_end_matches([' ', '\t']).len()).max(vstart);
        items.push(Item::KeyVal { section: section.clone(), key: key.to_string(), val: (vstart, vend), line_end: term_end });
    }
    items
}

pub fn parse(text: &str) -> Vec<ConfigEntry> {
    scan(text)
        .into_iter()
        .filter_map(|i| match i {
            Item::KeyVal { section, key, val, .. } => Some(entry(&section, &key, &text[val.0..val.1])),
            Item::Section => None,
        })
        .take(super::MAX_ENTRIES)
        .collect()
}

fn sec_eq(a: &str, b: &str) -> bool {
    a == b || a.eq_ignore_ascii_case(b)
}

pub fn apply_edits(text: &str, edits: &[ConfigEdit]) -> AppResult<String> {
    let mut out = text.to_string();
    for e in edits {
        if e.value.contains('\n') || e.value.contains('\r') {
            return Err(AppError::InvalidInput(format!("value for {} must be a single line", e.key)));
        }
        if e.key.trim().is_empty() || e.key.contains('=') || e.key.contains('\n') {
            return Err(AppError::InvalidInput(format!("invalid key '{}'", e.key)));
        }
        out = set(&out, &e.section, &e.key, &e.value);
    }
    Ok(out)
}

fn set(text: &str, section: &str, key: &str, value: &str) -> String {
    let items = scan(text);
    // Exact section/key match first (last occurrence), then case-insensitive.
    let find = |exact: bool| {
        items.iter().rev().find_map(|i| match i {
            Item::KeyVal { section: s, key: k, val, .. }
                if (if exact { s == section && k == key } else { sec_eq(s, section) && k.eq_ignore_ascii_case(key) }) =>
            {
                Some(*val)
            }
            _ => None,
        })
    };
    if let Some((vs, ve)) = find(true).or_else(|| find(false)) {
        return format!("{}{}{}", &text[..vs], value, &text[ve..]);
    }
    let eol = eol_of(text);
    let line = format!("{key}={value}");
    // Insert after the last key of the section if it exists.
    let last_in_section = items.iter().rev().find_map(|i| match i {
        Item::KeyVal { section: s, line_end, .. } if sec_eq(s, section) => Some(*line_end),
        _ => None,
    });
    let section_header_end = {
        // Section exists but has no keys: find its header line end.
        let mut found = None;
        if !section.is_empty() {
            for (start, end, term_end) in lines(text) {
                let t = text[start..end].trim();
                if t.starts_with('[') && t.ends_with(']') && sec_eq(&t[1..t.len() - 1], section) {
                    found = Some(term_end);
                }
            }
        }
        found
    };
    if let Some(pos) = last_in_section.or(section_header_end) {
        let mut s = text[..pos].to_string();
        if !s.ends_with('\n') {
            s.push_str(eol);
        }
        s.push_str(&line);
        s.push_str(eol);
        s.push_str(&text[pos..]);
        return s;
    }
    if section.is_empty() {
        // Top-level key goes to the very top of the file.
        return format!("{line}{eol}{text}");
    }
    let mut s = text.to_string();
    if !s.is_empty() && !s.ends_with('\n') {
        s.push_str(eol);
    }
    if !s.is_empty() {
        s.push_str(eol);
    }
    s.push_str(&format!("[{section}]{eol}{line}{eol}"));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ed(s: &str, k: &str, v: &str) -> ConfigEdit {
        ConfigEdit { section: s.into(), key: k.into(), value: v.into() }
    }

    const SRC: &str = "; header comment\r\n[Video]\r\nResX = 1920\r\nResY=1080 \r\n# note\r\nFullscreen=False\r\n\r\n[Audio]\r\nVolume=0.5\r\nFullscreen=Nope\r\n";

    #[test]
    fn parses_sections_and_types() {
        let e = parse(SRC);
        assert_eq!(e.len(), 5);
        assert_eq!(e[0], entry("Video", "ResX", "1920"));
        assert_eq!(e[1].value, "1080");
        assert_eq!(e[2].value_type, "bool");
        assert_eq!(e[3].value_type, "float");
    }

    #[test]
    fn edit_preserves_everything_else() {
        let out = apply_edits(SRC, &[ed("Video", "ResX", "2560"), ed("Video", "Fullscreen", "True")]).unwrap();
        assert_eq!(
            out,
            "; header comment\r\n[Video]\r\nResX = 2560\r\nResY=1080 \r\n# note\r\nFullscreen=True\r\n\r\n[Audio]\r\nVolume=0.5\r\nFullscreen=Nope\r\n"
        );
    }

    #[test]
    fn duplicate_key_targets_last_in_section_only() {
        let out = apply_edits("[A]\nk=1\nk=2\n[B]\nk=3\n", &[ed("A", "k", "9")]).unwrap();
        assert_eq!(out, "[A]\nk=1\nk=9\n[B]\nk=3\n");
    }

    #[test]
    fn appends_missing_key_and_section() {
        let out = apply_edits("[A]\nk=1\n\n[B]\nz=2\n", &[ed("A", "n", "5")]).unwrap();
        assert_eq!(out, "[A]\nk=1\nn=5\n\n[B]\nz=2\n");
        let out = apply_edits("[A]\r\nk=1", &[ed("C", "n", "5")]).unwrap();
        assert_eq!(out, "[A]\r\nk=1\r\n\r\n[C]\r\nn=5\r\n");
        let out = apply_edits("a=1\n[S]\nb=2\n", &[ed("", "c", "3")]).unwrap();
        assert_eq!(out, "a=1\nc=3\n[S]\nb=2\n");
        let out = apply_edits("[S]\nb=2\n", &[ed("", "c", "3")]).unwrap();
        assert_eq!(out, "c=3\n[S]\nb=2\n");
    }

    #[test]
    fn keyless_text_file_style() {
        let src = "ambience volume = 0.12\nframes = full vsync\nresolution = 2560x1440\n";
        let e = parse(src);
        assert_eq!(e[1], entry("", "frames", "full vsync"));
        let out = apply_edits(src, &[ed("", "frames", "no vsync")]).unwrap();
        assert_eq!(out, "ambience volume = 0.12\nframes = no vsync\nresolution = 2560x1440\n");
    }

    #[test]
    fn case_insensitive_fallback() {
        let out = apply_edits("[Display]\nbFull Screen=1\n", &[ed("display", "bfull screen", "0")]).unwrap();
        assert_eq!(out, "[Display]\nbFull Screen=0\n");
    }

    #[test]
    fn rejects_multiline_values() {
        assert!(apply_edits("[A]\nk=1\n", &[ed("A", "k", "a\nb")]).is_err());
    }
}
