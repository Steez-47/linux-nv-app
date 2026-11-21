//! Steam KeyValues text with byte ranges for lossless LaunchOptions edits.

use std::ops::Range;

#[derive(Debug)]
pub(super) struct Field {
    pub key: String,
    pub value: Value,
    pub span: Range<usize>,
}

#[derive(Debug)]
pub(super) enum Value {
    Text(String, Range<usize>),
    Object(Vec<Field>, usize),
}

impl Value {
    pub fn field(&self, key: &str) -> Option<&Field> {
        self.fields()
            .iter()
            .find(|f| f.key.eq_ignore_ascii_case(key))
    }

    pub fn at(&self, path: &[&str]) -> Option<&Self> {
        path.iter()
            .try_fold(self, |node, key| Some(&node.field(key)?.value))
    }

    pub fn fields(&self) -> &[Field] {
        match self {
            Self::Object(fields, _) => fields,
            _ => &[],
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text, _) => Some(text),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.field(key)?.value.text()
    }
}

pub(super) fn parse(input: &str) -> Result<Value, &'static str> {
    let start = if input.starts_with('\u{feff}') { 3 } else { 0 };
    Parser { input, pos: start }.object(0)
}

pub(super) fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl Parser<'_> {
    fn skip_space(&mut self) {
        loop {
            self.pos += self.input[self.pos..].len() - self.input[self.pos..].trim_start().len();
            if !self.input[self.pos..].starts_with("//") {
                break;
            }
            self.pos += self.input[self.pos..]
                .find('\n')
                .unwrap_or(self.input.len() - self.pos);
        }
    }

    fn byte(&self) -> Option<u8> {
        self.input.as_bytes().get(self.pos).copied()
    }

    fn string(&mut self) -> Result<String, &'static str> {
        let start = self.pos;
        if self.byte() != Some(b'"') {
            while self
                .byte()
                .is_some_and(|b| !b.is_ascii_whitespace() && !b"{}\"".contains(&b))
            {
                self.pos += 1;
            }
            return self
                .input
                .get(start..self.pos)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .ok_or("expected a VDF string");
        }
        self.pos += 1;
        let mut result = String::new();
        let mut segment = self.pos;
        while let Some(byte) = self.byte() {
            match byte {
                b'"' => {
                    result.push_str(&self.input[segment..self.pos]);
                    self.pos += 1;
                    return Ok(result);
                }
                b'\\' if matches!(self.input.as_bytes().get(self.pos + 1), Some(b'"' | b'\\')) => {
                    result.push_str(&self.input[segment..self.pos]);
                    result.push(char::from(self.input.as_bytes()[self.pos + 1]));
                    self.pos += 2;
                    segment = self.pos;
                }
                _ => self.pos += 1,
            }
        }
        Err("unterminated VDF string")
    }

    fn object(&mut self, depth: usize) -> Result<Value, &'static str> {
        if depth > 64 {
            return Err("VDF nesting exceeds 64 levels");
        }
        let mut fields = Vec::new();
        loop {
            self.skip_space();
            let start = self.pos;
            match self.byte() {
                None if depth == 0 => return Ok(Value::Object(fields, start)),
                Some(b'}') if depth > 0 => {
                    self.pos += 1;
                    return Ok(Value::Object(fields, start));
                }
                None => return Err("unterminated VDF object"),
                _ => {}
            }
            let key = self.string()?;
            self.skip_space();
            let value = if self.byte() == Some(b'{') {
                self.pos += 1;
                self.object(depth + 1)?
            } else {
                let start = self.pos;
                let text = self.string()?;
                Value::Text(text, start..self.pos)
            };
            fields.push(Field {
                key,
                value,
                span: start..self.pos,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_ranges_and_accepts_steam_vdf() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("libraryfolders.vdf");
        let text = r#"// Steam
"LibraryFolders" { "0" { "Path" "/mnt/Steam \"Library\"" } 1 "/old/Steam" }"#;
        std::fs::write(&file, text).unwrap();
        let input = std::fs::read_to_string(file).unwrap();
        let vdf = parse(&input).unwrap();
        let path = vdf.at(&["libraryfolders", "0", "path"]).unwrap();
        assert_eq!(path.text(), Some(r#"/mnt/Steam "Library""#));
        let Value::Text(_, range) = path else {
            unreachable!()
        };
        assert_eq!(&input[range.clone()], quote(path.text().unwrap()));
        assert!(parse(r#""key" { "field" "truncated"#).is_err());
        assert!(parse("\"key\" {").is_err());
    }
}
