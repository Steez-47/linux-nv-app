//! Small span-tracking XML scanner/editor (no DOM rewrite): values are replaced in place so
//! comments, indentation, attribute order and the XML declaration stay byte-identical.
//! See the module docs of [`super`] for the flattening rules.

use super::{entry, MAX_ENTRIES};
use crate::error::{AppError, AppResult};
use crate::models::{ConfigEdit, ConfigEntry};

const MAX_DEPTH: usize = 64;

#[derive(Debug)]
struct Attr {
    name: String,
    value: String,
    span: (usize, usize),
}

#[derive(Debug, Default)]
struct El {
    name: String,
    attrs: Vec<Attr>,
    children: Vec<El>,
    /// Raw content span between `>` and `</` (only meaningful for non-self-closing elements).
    content: Option<(usize, usize)>,
    /// Text content when there are no child elements.
    text: Option<String>,
}

fn err(msg: &str, at: usize) -> AppError {
    AppError::InvalidInput(format!("invalid XML at byte {at}: {msg}"))
}

fn is_name_char(c: u8) -> bool {
    !(c.is_ascii_whitespace() || matches!(c, b'/' | b'>' | b'=' | b'<' | b'"' | b'\''))
}

pub fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(p) = rest.find('&') {
        out.push_str(&rest[..p]);
        rest = &rest[p..];
        if let Some(semi) = rest.find(';').filter(|&i| i <= 10) {
            let ent = &rest[1..semi];
            let rep = match ent {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                    u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32)
                }
                _ if ent.starts_with('#') => ent[1..].parse::<u32>().ok().and_then(char::from_u32),
                _ => None,
            };
            if let Some(c) = rep {
                out.push(c);
                rest = &rest[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

fn escape(s: &str, attr_quote: Option<char>) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' if attr_quote.is_none() => o.push_str("&gt;"),
            '"' if attr_quote == Some('"') => o.push_str("&quot;"),
            '\'' if attr_quote == Some('\'') => o.push_str("&apos;"),
            _ => o.push(c),
        }
    }
    o
}

struct Scanner<'a> {
    s: &'a str,
    b: &'a [u8],
    i: usize,
}

impl<'a> Scanner<'a> {
    fn skip_to(&mut self, pat: &str, what: &str) -> AppResult<()> {
        match self.s[self.i..].find(pat) {
            Some(p) => {
                self.i += p + pat.len();
                Ok(())
            }
            None => Err(err(&format!("unterminated {what}"), self.i)),
        }
    }

    fn doc(&mut self) -> AppResult<El> {
        let mut stack: Vec<El> = Vec::new();
        let mut root: Option<El> = None;
        while self.i < self.b.len() {
            if self.b[self.i] != b'<' {
                // Text: skip to next tag.
                match self.s[self.i..].find('<') {
                    Some(p) => self.i += p,
                    None => self.i = self.b.len(),
                }
                continue;
            }
            let rest = &self.s[self.i..];
            if rest.starts_with("<?") {
                self.skip_to("?>", "processing instruction")?;
            } else if rest.starts_with("<!--") {
                self.skip_to("-->", "comment")?;
            } else if rest.starts_with("<![CDATA[") {
                self.skip_to("]]>", "CDATA section")?;
            } else if rest.starts_with("<!") {
                // DOCTYPE, possibly with an internal subset.
                let mut depth = 0i32;
                while self.i < self.b.len() {
                    match self.b[self.i] {
                        b'[' => depth += 1,
                        b']' => depth -= 1,
                        b'>' if depth <= 0 => break,
                        _ => {}
                    }
                    self.i += 1;
                }
                self.i += 1;
            } else if rest.starts_with("</") {
                let close_start = self.i;
                self.skip_to(">", "end tag")?;
                let name = self.s[close_start + 2..self.i - 1].trim();
                let mut el = stack.pop().ok_or_else(|| err("unexpected end tag", close_start))?;
                if el.name != name {
                    return Err(err(&format!("expected </{}> but found </{name}>", el.name), close_start));
                }
                if let Some((open_end, _)) = el.content {
                    el.content = Some((open_end, close_start));
                    if el.children.is_empty() {
                        let raw = &self.s[open_end..close_start];
                        let raw = raw.strip_prefix("<![CDATA[").and_then(|r| r.strip_suffix("]]>")).map(str::to_string);
                        el.text = Some(match raw {
                            Some(c) => c,
                            None => unescape(self.s[open_end..close_start].trim()),
                        });
                    }
                }
                match stack.last_mut() {
                    Some(parent) => parent.children.push(el),
                    None => {
                        if root.is_some() {
                            return Err(err("multiple root elements", close_start));
                        }
                        root = Some(el);
                    }
                }
            } else {
                let el = self.start_tag(&mut stack, &mut root)?;
                if let Some(el) = el {
                    if stack.len() >= MAX_DEPTH {
                        return Err(err("nesting too deep", self.i));
                    }
                    stack.push(el);
                }
            }
        }
        if !stack.is_empty() {
            return Err(err(&format!("unclosed element <{}>", stack.last().unwrap().name), self.i));
        }
        root.ok_or_else(|| err("no root element", 0))
    }

    /// Parses a start tag at `self.i`. Returns Some(el) for an opening tag (to be pushed), or
    /// None for a self-closing tag (already attached to its parent / root).
    fn start_tag(&mut self, stack: &mut [El], root: &mut Option<El>) -> AppResult<Option<El>> {
        let tag_start = self.i;
        self.i += 1;
        let ns = self.i;
        while self.i < self.b.len() && is_name_char(self.b[self.i]) {
            self.i += 1;
        }
        if self.i == ns {
            return Err(err("empty tag name", tag_start));
        }
        let mut el = El { name: self.s[ns..self.i].to_string(), ..Default::default() };
        loop {
            while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
                self.i += 1;
            }
            match self.b.get(self.i) {
                None => return Err(err("unterminated tag", tag_start)),
                Some(b'>') => {
                    self.i += 1;
                    el.content = Some((self.i, self.i));
                    return Ok(Some(el));
                }
                Some(b'/') => {
                    if self.b.get(self.i + 1) != Some(&b'>') {
                        return Err(err("expected '/>'", self.i));
                    }
                    self.i += 2;
                    match stack.last_mut() {
                        Some(parent) => parent.children.push(el),
                        None => {
                            if root.is_some() {
                                return Err(err("multiple root elements", tag_start));
                            }
                            *root = Some(el);
                        }
                    }
                    return Ok(None);
                }
                Some(_) => {
                    let an = self.i;
                    while self.i < self.b.len() && is_name_char(self.b[self.i]) {
                        self.i += 1;
                    }
                    if self.i == an {
                        return Err(err("bad attribute", self.i));
                    }
                    let name = self.s[an..self.i].to_string();
                    while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
                        self.i += 1;
                    }
                    if self.b.get(self.i) != Some(&b'=') {
                        return Err(err("attribute without value", self.i));
                    }
                    self.i += 1;
                    while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
                        self.i += 1;
                    }
                    let q = *self.b.get(self.i).ok_or_else(|| err("unterminated tag", tag_start))?;
                    if q != b'"' && q != b'\'' {
                        return Err(err("attribute value must be quoted", self.i));
                    }
                    let vs = self.i + 1;
                    let ve = self.s[vs..].find(q as char).map(|p| vs + p).ok_or_else(|| err("unterminated attribute", vs))?;
                    el.attrs.push(Attr { name, value: unescape(&self.s[vs..ve]), span: (vs, ve) });
                    self.i = ve + 1;
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Target {
    Attr { span: (usize, usize), quote: char },
    Text { span: (usize, usize) },
}

struct Flat {
    section: String,
    key: String,
    value: String,
    target: Target,
}

fn idx_name(name: &str, siblings: &[El]) -> impl Fn(usize) -> String {
    let total = siblings.iter().filter(|s| s.name == name).count();
    let name = name.to_string();
    move |n| if total > 1 { format!("{name}[{n}]") } else { name.clone() }
}

fn attr_quote(text: &str, span: (usize, usize)) -> char {
    if span.0 > 0 && text.as_bytes()[span.0 - 1] == b'\'' { '\'' } else { '"' }
}

fn flatten_el(text: &str, el: &El, section: &str, display: &str, parent_is_unity: bool, out: &mut Vec<Flat>) {
    if out.len() >= MAX_ENTRIES {
        return;
    }
    if el.children.is_empty() {
        let pref_name = if parent_is_unity && el.name == "pref" {
            el.attrs.iter().find(|a| a.name == "name").map(|a| a.value.clone())
        } else {
            None
        };
        let key = pref_name.clone().unwrap_or_else(|| display.to_string());
        let value_attr = el.attrs.iter().find(|a| a.name == "value");
        match (value_attr, &el.text) {
            (Some(a), _) => out.push(Flat {
                section: section.to_string(),
                key: key.clone(),
                value: a.value.clone(),
                target: Target::Attr { span: a.span, quote: attr_quote(text, a.span) },
            }),
            (None, Some(t)) if !t.is_empty() => {
                let (open_end, close_start) = el.content.unwrap_or((0, 0));
                out.push(Flat { section: section.to_string(), key: key.clone(), value: t.clone(), target: Target::Text { span: (open_end, close_start) } })
            }
            _ => {}
        }
        if pref_name.is_some() {
            return;
        }
        for a in el.attrs.iter().filter(|a| a.name != "value") {
            out.push(Flat {
                section: section.to_string(),
                key: format!("{display}@{}", a.name),
                value: a.value.clone(),
                target: Target::Attr { span: a.span, quote: attr_quote(text, a.span) },
            });
        }
        return;
    }
    // Container: attributes are keyed "@attr" in the container's own section.
    for a in &el.attrs {
        out.push(Flat {
            section: section.to_string(),
            key: format!("@{}", a.name),
            value: a.value.clone(),
            target: Target::Attr { span: a.span, quote: attr_quote(text, a.span) },
        });
    }
    let mut counters: std::collections::HashMap<&str, usize> = Default::default();
    for c in &el.children {
        let n = counters.entry(c.name.as_str()).or_insert(0);
        *n += 1;
        let disp = idx_name(&c.name, &el.children)(*n);
        if c.children.is_empty() {
            flatten_el(text, c, section, &disp, el.name == "unity_prefs", out);
        } else {
            let sub = if section.is_empty() { disp.clone() } else { format!("{section}/{disp}") };
            flatten_el(text, c, &sub, &disp, false, out);
        }
    }
}

fn flat(text: &str) -> AppResult<Vec<Flat>> {
    let mut sc = Scanner { s: text, b: text.as_bytes(), i: 0 };
    let root = sc.doc()?;
    let mut out = Vec::new();
    flatten_el(text, &root, "", &root.name, false, &mut out);
    Ok(out)
}

pub fn parse(text: &str) -> AppResult<Vec<ConfigEntry>> {
    Ok(flat(text)?.iter().map(|f| entry(&f.section, &f.key, &f.value)).collect())
}

pub fn apply_edits(text: &str, edits: &[ConfigEdit]) -> AppResult<String> {
    let mut out = text.to_string();
    for e in edits {
        let f = flat(&out)?;
        let hit = f
            .iter()
            .find(|x| x.section == e.section && x.key == e.key)
            .ok_or_else(|| AppError::NotFound(format!("'{}' not found in '{}'", e.key, e.section)))?;
        let (span, rendered) = match hit.target {
            Target::Attr { span, quote } => (span, escape(&e.value, Some(quote))),
            Target::Text { span } => (span, escape(&e.value, None)),
        };
        out = format!("{}{}{}", &out[..span.0], rendered, &out[span.1..]);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\n<root ver='2'>\n  <!-- c -->\n  <video>\n    <vSync value=\"1\" />\n    <quality>kSettingLevel_High</quality>\n    <res w=\"1\" value=\"2\"/>\n  </video>\n  <item>a</item>\n  <item>b &amp; c</item>\n</root>";

    #[test]
    fn flatten_rules() {
        let e = parse(SRC).unwrap();
        let got: Vec<_> = e.iter().map(|x| format!("{}|{}|{}", x.section, x.key, x.value)).collect();
        assert_eq!(
            got,
            vec![
                "|@ver|2",
                "video|vSync|1",
                "video|quality|kSettingLevel_High",
                "video|res|2",
                "video|res@w|1",
                "|item[1]|a",
                "|item[2]|b & c"
            ]
        );
    }

    #[test]
    fn edits_preserve_bytes() {
        let out = apply_edits(
            SRC,
            &[
                ConfigEdit { section: "video".into(), key: "vSync".into(), value: "0".into() },
                ConfigEdit { section: "video".into(), key: "quality".into(), value: "kSettingLevel_Low".into() },
                ConfigEdit { section: "".into(), key: "item[2]".into(), value: "x<y".into() },
                ConfigEdit { section: "".into(), key: "@ver".into(), value: "3".into() },
            ],
        )
        .unwrap();
        assert_eq!(
            out,
            SRC.replace("value=\"1\" />", "value=\"0\" />")
                .replace("kSettingLevel_High", "kSettingLevel_Low")
                .replace("b &amp; c", "x&lt;y")
                .replace("ver='2'", "ver='3'")
        );
    }

    #[test]
    fn unity_prefs_keys() {
        let src = "<unity_prefs version_major=\"1\">\n  <pref name=\"Screenmanager Resolution Width\" type=\"int\">1920</pref>\n  <pref name=\"Screenmanager Is Fullscreen mode\" type=\"int\">1</pref>\n</unity_prefs>";
        let e = parse(src).unwrap();
        assert_eq!(e[1], entry("", "Screenmanager Resolution Width", "1920"));
        let out = apply_edits(src, &[ConfigEdit { section: "".into(), key: "Screenmanager Resolution Width".into(), value: "2560".into() }]).unwrap();
        assert!(out.contains(">2560</pref>") && out.contains(">1</pref>"));
    }

    #[test]
    fn malformed_is_an_error() {
        assert!(parse("<a><b></a>").is_err());
        assert!(parse("<a>").is_err());
        assert!(parse("<a x=1/>").is_err());
        assert!(parse("").is_err());
    }
}
