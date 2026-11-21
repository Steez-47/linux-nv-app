//! Source-engine / Quake style `command value` / `command "value"` config files.
//!
//! `bind`/`alias`/`unbind` lines are keyed as `bind <arg1>` so each binding is its own entry.
//! Edits target the last occurrence (later lines override earlier ones in these engines).

use super::{entry, eol_of, lines};
use crate::error::{AppError, AppResult};
use crate::models::{ConfigEdit, ConfigEntry};

struct Cmd {
    key: String,
    val: (usize, usize),
    quoted: bool,
}

fn token_end(s: &str, from: usize) -> usize {
    let b = s.as_bytes();
    let mut i = from;
    if i < b.len() && b[i] == b'"' {
        i += 1;
        while i < b.len() && b[i] != b'"' {
            i += 1;
        }
        return (i + 1).min(b.len());
    }
    while i < b.len() && !b[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn skip_ws(s: &str, mut i: usize) -> usize {
    let b = s.as_bytes();
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    i
}

fn unquote(t: &str) -> &str {
    t.strip_prefix('"').map(|r| r.strip_suffix('"').unwrap_or(r)).unwrap_or(t)
}

fn scan(text: &str) -> Vec<Cmd> {
    let mut out = Vec::new();
    for (start, end, _) in lines(text) {
        let line = &text[start..end];
        let t = line.trim_start();
        if t.is_empty() || t.starts_with("//") || t.starts_with('#') || t.starts_with(';') {
            continue;
        }
        let k0 = line.len() - t.len();
        let k1 = token_end(line, k0);
        let mut key = unquote(&line[k0..k1]).to_string();
        let mut p = skip_ws(line, k1);
        if matches!(key.as_str(), "bind" | "alias" | "unbind" | "bindsym") && p < line.len() {
            let a1 = token_end(line, p);
            key = format!("{key} {}", unquote(&line[p..a1]));
            p = skip_ws(line, a1);
        }
        if p >= line.len() {
            out.push(Cmd { key, val: (end, end), quoted: false });
            continue;
        }
        let (vs, ve, quoted) = if line.as_bytes()[p] == b'"' {
            let e = token_end(line, p);
            let closed = e > p + 1 && line.as_bytes()[e - 1] == b'"';
            (p + 1, if closed { e - 1 } else { e }, true)
        } else {
            let mut e = line.len();
            if let Some(c) = line[p..].find(" //") {
                e = p + c;
            }
            let trimmed = line[p..e].trim_end().len();
            (p, p + trimmed, false)
        };
        out.push(Cmd { key, val: (start + vs, start + ve), quoted });
    }
    out
}

pub fn parse(text: &str) -> Vec<ConfigEntry> {
    scan(text).iter().map(|c| entry("", &c.key, &text[c.val.0..c.val.1])).take(super::MAX_ENTRIES).collect()
}

pub fn apply_edits(text: &str, edits: &[ConfigEdit]) -> AppResult<String> {
    let mut out = text.to_string();
    for e in edits {
        if e.value.contains('\n') || e.value.contains('"') {
            return Err(AppError::InvalidInput(format!("invalid value for {}", e.key)));
        }
        let cmds = scan(&out);
        if let Some(c) = cmds.iter().rev().find(|c| c.key == e.key) {
            if c.val.0 == c.val.1 && !c.quoted {
                // Key with no value: append after the key.
                out = format!("{} {}{}", &out[..c.val.0].trim_end_matches([' ', '\t']), e.value, &out[c.val.1..]);
            } else {
                out = format!("{}{}{}", &out[..c.val.0], e.value, &out[c.val.1..]);
            }
            continue;
        }
        let any_quoted = cmds.iter().any(|c| c.quoted);
        let eol = eol_of(&out);
        let v = if any_quoted || e.value.is_empty() || e.value.contains(char::is_whitespace) {
            format!("\"{}\"", e.value)
        } else {
            e.value.clone()
        };
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str(eol);
        }
        out.push_str(&format!("{} {}{}", e.key, v, eol));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_edit() {
        let src = "// comment\nfps_max \"144\"\nmat_vsync 0 // inline\nbind F1 \"toggle x\"\n\nbind F2 y\n";
        let e = parse(src);
        assert_eq!(e[0], entry("", "fps_max", "144"));
        assert_eq!(e[1].value, "0");
        assert_eq!(e[2], entry("", "bind F1", "toggle x"));
        assert_eq!(e[3], entry("", "bind F2", "y"));
        let out = apply_edits(
            src,
            &[
                ConfigEdit { section: "".into(), key: "fps_max".into(), value: "240".into() },
                ConfigEdit { section: "".into(), key: "mat_vsync".into(), value: "1".into() },
                ConfigEdit { section: "".into(), key: "new_cvar".into(), value: "a b".into() },
            ],
        )
        .unwrap();
        assert_eq!(
            out,
            "// comment\nfps_max \"240\"\nmat_vsync 1 // inline\nbind F1 \"toggle x\"\n\nbind F2 y\nnew_cvar \"a b\"\n"
        );
    }
}
