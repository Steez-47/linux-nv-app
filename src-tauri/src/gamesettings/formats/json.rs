//! Span-tracking JSON parser/editor: values are replaced in place so indentation, key
//! order, `"key" : value` spacing and everything else stay exactly as the game wrote them.
//! Tolerates `//` and `/* */` comments and trailing commas (JSONC).

use super::{entry, MAX_ENTRIES};
use crate::error::{AppError, AppResult};
use crate::models::{ConfigEdit, ConfigEntry};

const MAX_DEPTH: usize = 64;
const MAX_ARRAY: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Str,
    Num,
    Bool,
    Null,
}

#[derive(Debug)]
enum Node {
    Obj(Vec<(String, Node)>),
    Arr(Vec<Node>),
    Scalar { kind: Kind, text: String, span: (usize, usize) },
}

struct P<'a> {
    s: &'a str,
    b: &'a [u8],
    i: usize,
}

fn err(msg: &str, at: usize) -> AppError {
    AppError::InvalidInput(format!("invalid JSON at byte {at}: {msg}"))
}

impl<'a> P<'a> {
    fn ws(&mut self) -> AppResult<()> {
        loop {
            while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
                self.i += 1;
            }
            if self.b.get(self.i) == Some(&b'/') {
                match self.b.get(self.i + 1) {
                    Some(b'/') => {
                        while self.i < self.b.len() && self.b[self.i] != b'\n' {
                            self.i += 1;
                        }
                        continue;
                    }
                    Some(b'*') => {
                        match self.s[self.i + 2..].find("*/") {
                            Some(p) => self.i += 2 + p + 2,
                            None => return Err(err("unterminated comment", self.i)),
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            return Ok(());
        }
    }

    fn string(&mut self) -> AppResult<(String, (usize, usize))> {
        let open = self.i;
        self.i += 1;
        let mut out = String::new();
        let mut seg = self.i;
        loop {
            match self.b.get(self.i) {
                None => return Err(err("unterminated string", open)),
                Some(b'"') => break,
                Some(b'\\') => {
                    out.push_str(&self.s[seg..self.i]);
                    let c = *self.b.get(self.i + 1).ok_or_else(|| err("bad escape", self.i))?;
                    self.i += 2;
                    match c {
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'/' => out.push('/'),
                        b'\\' => out.push('\\'),
                        b'"' => out.push('"'),
                        b'u' => {
                            let hex = self.s.get(self.i..self.i + 4).ok_or_else(|| err("bad \\u escape", self.i))?;
                            let mut cp = u32::from_str_radix(hex, 16).map_err(|_| err("bad \\u escape", self.i))?;
                            self.i += 4;
                            if (0xD800..0xDC00).contains(&cp)
                                && self.s[self.i..].starts_with("\\u")
                                && let Some(lo) = self.s.get(self.i + 2..self.i + 6).and_then(|h| u32::from_str_radix(h, 16).ok())
                                && (0xDC00..0xE000).contains(&lo)
                            {
                                cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                self.i += 6;
                            }
                            out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                        }
                        _ => return Err(err("bad escape", self.i)),
                    }
                    seg = self.i;
                }
                Some(_) => self.i += 1,
            }
        }
        out.push_str(&self.s[seg..self.i]);
        let span = (open, self.i + 1);
        self.i += 1;
        Ok((out, span))
    }

    fn value(&mut self, depth: usize) -> AppResult<Node> {
        if depth > MAX_DEPTH {
            return Err(err("nesting too deep", self.i));
        }
        self.ws()?;
        match self.b.get(self.i) {
            None => Err(err("unexpected end", self.i)),
            Some(b'{') => {
                self.i += 1;
                let mut items = Vec::new();
                loop {
                    self.ws()?;
                    match self.b.get(self.i) {
                        Some(b'}') => {
                            self.i += 1;
                            break;
                        }
                        Some(b'"') => {
                            let (k, _) = self.string()?;
                            self.ws()?;
                            if self.b.get(self.i) != Some(&b':') {
                                return Err(err("expected ':'", self.i));
                            }
                            self.i += 1;
                            let v = self.value(depth + 1)?;
                            items.push((k, v));
                            self.ws()?;
                            match self.b.get(self.i) {
                                Some(b',') => self.i += 1,
                                Some(b'}') => {}
                                _ => return Err(err("expected ',' or '}'", self.i)),
                            }
                        }
                        _ => return Err(err("expected key or '}'", self.i)),
                    }
                }
                Ok(Node::Obj(items))
            }
            Some(b'[') => {
                self.i += 1;
                let mut items = Vec::new();
                loop {
                    self.ws()?;
                    if self.b.get(self.i) == Some(&b']') {
                        self.i += 1;
                        break;
                    }
                    items.push(self.value(depth + 1)?);
                    self.ws()?;
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {}
                        _ => return Err(err("expected ',' or ']'", self.i)),
                    }
                }
                Ok(Node::Arr(items))
            }
            Some(b'"') => {
                let (text, span) = self.string()?;
                Ok(Node::Scalar { kind: Kind::Str, text, span })
            }
            Some(_) => {
                let start = self.i;
                while self.i < self.b.len() && !matches!(self.b[self.i], b',' | b'}' | b']' | b' ' | b'\t' | b'\r' | b'\n' | b'/') {
                    self.i += 1;
                }
                let lit = &self.s[start..self.i];
                let kind = match lit {
                    "true" | "false" => Kind::Bool,
                    "null" => Kind::Null,
                    _ if serde_json::from_str::<serde_json::Number>(lit).is_ok() => Kind::Num,
                    _ => return Err(err("unexpected token", start)),
                };
                Ok(Node::Scalar { kind, text: lit.to_string(), span: (start, self.i) })
            }
        }
    }
}

fn parse_doc(text: &str) -> AppResult<Node> {
    let mut p = P { s: text, b: text.as_bytes(), i: 0 };
    let v = p.value(0)?;
    p.ws()?;
    if p.i != text.len() {
        return Err(err("trailing characters", p.i));
    }
    match v {
        Node::Scalar { .. } => Err(AppError::InvalidInput("JSON config must be an object or array".into())),
        v => Ok(v),
    }
}

fn esc(seg: &str) -> String {
    seg.replace('~', "~0").replace('/', "~1")
}

struct Flat {
    section: String,
    key: String,
    kind: Kind,
    text: String,
    span: (usize, usize),
}

fn flatten(node: &Node, path: &mut Vec<String>, out: &mut Vec<Flat>) {
    if out.len() >= MAX_ENTRIES {
        return;
    }
    match node {
        Node::Obj(items) => {
            for (k, v) in items {
                walk_child(v, k, path, out);
            }
        }
        Node::Arr(items) => {
            for (i, v) in items.iter().take(MAX_ARRAY).enumerate() {
                walk_child(v, &i.to_string(), path, out);
            }
        }
        Node::Scalar { .. } => {}
    }
}

fn walk_child(v: &Node, key: &str, path: &mut Vec<String>, out: &mut Vec<Flat>) {
    match v {
        Node::Scalar { kind, text, span } => out.push(Flat {
            section: path.iter().map(|s| esc(s)).collect::<Vec<_>>().join("/"),
            key: key.to_string(),
            kind: *kind,
            text: text.clone(),
            span: *span,
        }),
        other => {
            path.push(key.to_string());
            flatten(other, path, out);
            path.pop();
        }
    }
}

fn flat(text: &str) -> AppResult<Vec<Flat>> {
    let doc = parse_doc(text)?;
    let mut out = Vec::new();
    flatten(&doc, &mut Vec::new(), &mut out);
    Ok(out)
}

pub fn parse(text: &str) -> AppResult<Vec<ConfigEntry>> {
    Ok(flat(text)?.iter().map(|f| entry(&f.section, &f.key, &f.text)).collect())
}

fn render(kind: Kind, old: &str, new: &str, key: &str) -> AppResult<String> {
    let t = new.trim();
    let bad = |what: &str| AppError::InvalidInput(format!("'{new}' is not a valid {what} for {key}"));
    match kind {
        Kind::Str => Ok(serde_json::to_string(new)?),
        Kind::Bool => match t.to_ascii_lowercase().as_str() {
            "true" | "1" => Ok("true".into()),
            "false" | "0" => Ok("false".into()),
            _ => Err(bad("boolean")),
        },
        Kind::Num => {
            if serde_json::from_str::<serde_json::Number>(t).is_ok() {
                Ok(t.to_string())
            } else if let Ok(f) = t.parse::<f64>() {
                if f.is_finite() { Ok(serde_json::to_string(&f)?) } else { Err(bad("number")) }
            } else {
                Err(bad("number"))
            }
        }
        Kind::Null => {
            let _ = old;
            if serde_json::from_str::<serde_json::Number>(t).is_ok() || matches!(t, "true" | "false") {
                Ok(t.to_string())
            } else {
                Ok(serde_json::to_string(new)?)
            }
        }
    }
}

pub fn apply_edits(text: &str, edits: &[ConfigEdit]) -> AppResult<String> {
    let mut out = text.to_string();
    for e in edits {
        let f = flat(&out)?;
        let hit = f
            .iter()
            .find(|x| x.section == e.section && x.key == e.key)
            .ok_or_else(|| AppError::NotFound(format!("'{}' not found in '{}'", e.key, e.section)))?;
        let lit = render(hit.kind, &hit.text, &e.value, &e.key)?;
        out = format!("{}{}{}", &out[..hit.span.0], lit, &out[hit.span.1..]);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "{ \n\t\"Display\" : { \n\t\t\"MaxFps\" : 200, \n\t\t\"Mode\" : \"windowedfull\", \n\t\t\"Vsync\" : false, \n\t\t\"Decals_3D (TextureDecals)\" : true \n\t}, \n\t\"list\": [1, 2.5, \"x\"], // trailing\n\t\"a/b\": {\"c\": null}\n}\n";

    #[test]
    fn flattens_with_sections() {
        let e = parse(SRC).unwrap();
        assert_eq!(e[0], entry("Display", "MaxFps", "200"));
        assert_eq!(e[1], entry("Display", "Mode", "windowedfull"));
        assert_eq!(e[2].value_type, "bool");
        assert_eq!(e[3].key, "Decals_3D (TextureDecals)");
        assert_eq!(e[5], entry("list", "1", "2.5"));
        assert_eq!(e[7], entry("a~1b", "c", "null"));
    }

    #[test]
    fn edits_keep_layout() {
        let out = apply_edits(
            SRC,
            &[
                ConfigEdit { section: "Display".into(), key: "MaxFps".into(), value: "144".into() },
                ConfigEdit { section: "Display".into(), key: "Mode".into(), value: "fullscreen".into() },
                ConfigEdit { section: "Display".into(), key: "Vsync".into(), value: "true".into() },
                ConfigEdit { section: "list".into(), key: "0".into(), value: "9".into() },
            ],
        )
        .unwrap();
        assert_eq!(
            out,
            SRC.replace("200", "144").replace("windowedfull", "fullscreen").replace("false", "true").replace("[1,", "[9,")
        );
    }

    #[test]
    fn type_errors_and_invalid() {
        let bad = ConfigEdit { section: "Display".into(), key: "MaxFps".into(), value: "abc".into() };
        assert!(apply_edits(SRC, &[bad]).is_err());
        assert!(parse("{\"a\": }").is_err());
        assert!(parse("[1,2").is_err());
        assert!(parse("42").is_err());
    }

    #[test]
    fn unicode_escapes() {
        let e = parse("{\"k\": \"\\u00e9\\ud83d\\ude00\"}").unwrap();
        assert_eq!(e[0].value, "é😀");
    }
}
