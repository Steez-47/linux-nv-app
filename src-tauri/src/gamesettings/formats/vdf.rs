//! Valve KeyValues (VDF) editor: `"key" "value"` pairs and `"key" { ... }` blocks.
//! Values are edited in place (inside their quotes); everything else is preserved.

use super::{entry, MAX_ENTRIES};
use crate::error::{AppError, AppResult};
use crate::models::{ConfigEdit, ConfigEntry};

#[derive(Debug)]
enum Val {
    Str { text: String, span: (usize, usize) },
    Block(Vec<Pair>),
}

#[derive(Debug)]
struct Pair {
    key: String,
    val: Val,
}

#[derive(Debug, PartialEq)]
enum Tok {
    Str(String, (usize, usize)),
    Open,
    Close,
}

fn lex(text: &str) -> AppResult<Vec<Tok>> {
    let b = text.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        match b[i] {
            c if c.is_ascii_whitespace() => i += 1,
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'{' => {
                out.push(Tok::Open);
                i += 1;
            }
            b'}' => {
                out.push(Tok::Close);
                i += 1;
            }
            b'"' => {
                let start = i + 1;
                i += 1;
                let mut s = String::new();
                let mut seg = start;
                loop {
                    if i >= b.len() {
                        return Err(AppError::InvalidInput("unterminated string in VDF file".into()));
                    }
                    match b[i] {
                        b'"' => break,
                        b'\\' if i + 1 < b.len() => {
                            s.push_str(&text[seg..i]);
                            s.push(match b[i + 1] {
                                b'n' => '\n',
                                b't' => '\t',
                                b'\\' => '\\',
                                b'"' => '"',
                                o => o as char,
                            });
                            i += 2;
                            seg = i;
                        }
                        _ => i += 1,
                    }
                }
                s.push_str(&text[seg..i]);
                out.push(Tok::Str(s, (start, i)));
                i += 1;
            }
            _ => {
                let start = i;
                while i < b.len() && !b[i].is_ascii_whitespace() && !matches!(b[i], b'{' | b'}' | b'"') {
                    i += 1;
                }
                out.push(Tok::Str(text[start..i].to_string(), (start, i)));
            }
        }
    }
    Ok(out)
}

fn parse_block(toks: &[Tok], pos: &mut usize, depth: usize) -> AppResult<Vec<Pair>> {
    if depth > 64 {
        return Err(AppError::InvalidInput("VDF nesting too deep".into()));
    }
    let mut pairs = Vec::new();
    while *pos < toks.len() {
        match &toks[*pos] {
            Tok::Close => return Ok(pairs),
            Tok::Open => return Err(AppError::InvalidInput("unexpected '{' in VDF file".into())),
            Tok::Str(k, _) => {
                *pos += 1;
                match toks.get(*pos) {
                    Some(Tok::Str(v, span)) => {
                        pairs.push(Pair { key: k.clone(), val: Val::Str { text: v.clone(), span: *span } });
                        *pos += 1;
                    }
                    Some(Tok::Open) => {
                        *pos += 1;
                        let inner = parse_block(toks, pos, depth + 1)?;
                        if toks.get(*pos) != Some(&Tok::Close) {
                            return Err(AppError::InvalidInput("missing '}' in VDF file".into()));
                        }
                        *pos += 1;
                        pairs.push(Pair { key: k.clone(), val: Val::Block(inner) });
                    }
                    _ => return Err(AppError::InvalidInput(format!("key '{k}' has no value in VDF file"))),
                }
            }
        }
    }
    Ok(pairs)
}

fn parse_doc(text: &str) -> AppResult<Vec<Pair>> {
    let toks = lex(text)?;
    let mut pos = 0;
    let pairs = parse_block(&toks, &mut pos, 0)?;
    if pos != toks.len() {
        return Err(AppError::InvalidInput("unbalanced '}' in VDF file".into()));
    }
    Ok(pairs)
}

struct Flat {
    section: String,
    key: String,
    value: String,
    span: (usize, usize),
}

fn flatten(pairs: &[Pair], path: &str, out: &mut Vec<Flat>) {
    for p in pairs {
        if out.len() >= MAX_ENTRIES {
            return;
        }
        match &p.val {
            Val::Str { text, span } => {
                out.push(Flat { section: path.to_string(), key: p.key.clone(), value: text.clone(), span: *span })
            }
            Val::Block(inner) => {
                let np = if path.is_empty() { p.key.clone() } else { format!("{path}/{}", p.key) };
                flatten(inner, &np, out);
            }
        }
    }
}

pub fn parse(text: &str) -> AppResult<Vec<ConfigEntry>> {
    let mut flat = Vec::new();
    flatten(&parse_doc(text)?, "", &mut flat);
    Ok(flat.iter().map(|f| entry(&f.section, &f.key, &f.value)).collect())
}

pub fn apply_edits(text: &str, edits: &[ConfigEdit]) -> AppResult<String> {
    let mut out = text.to_string();
    for e in edits {
        if e.value.contains('"') || e.value.contains('\n') {
            return Err(AppError::InvalidInput(format!("invalid value for {}", e.key)));
        }
        let mut flat = Vec::new();
        flatten(&parse_doc(&out)?, "", &mut flat);
        let hit = flat
            .iter()
            .find(|f| f.section == e.section && f.key == e.key)
            .or_else(|| flat.iter().find(|f| f.section.eq_ignore_ascii_case(&e.section) && f.key.eq_ignore_ascii_case(&e.key)))
            .ok_or_else(|| AppError::NotFound(format!("'{}' not found in section '{}'", e.key, e.section)))?;
        out = format!("{}{}{}", &out[..hit.span.0], e.value, &out[hit.span.1..]);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "\"video.cfg\"\n{\n\t\"Version\"\t\t\"15\"\n\t\"setting.fullscreen\"\t\t\"1\"\n\t// c\n\t\"nested\"\n\t{\n\t\t\"a\" \"x y\"\n\t}\n}\n";

    #[test]
    fn parse_flatten() {
        let e = parse(SRC).unwrap();
        assert_eq!(e[0], entry("video.cfg", "Version", "15"));
        assert_eq!(e[2], entry("video.cfg/nested", "a", "x y"));
    }

    #[test]
    fn edit_in_place() {
        let out = apply_edits(
            SRC,
            &[
                ConfigEdit { section: "video.cfg".into(), key: "setting.fullscreen".into(), value: "0".into() },
                ConfigEdit { section: "video.cfg/nested".into(), key: "a".into(), value: "z".into() },
            ],
        )
        .unwrap();
        assert_eq!(out, SRC.replace("\"1\"", "\"0\"").replace("x y", "z"));
    }

    #[test]
    fn invalid_files_error() {
        assert!(parse("\"a\" {").is_err());
        assert!(parse("\"a\"").is_err());
    }
}
