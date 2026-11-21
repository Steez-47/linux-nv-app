//! Text I/O, encoding round-tripping, backups (`<file>.nvctl-bak`) and atomic writes.

use crate::error::{AppError, AppResult};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const BACKUP_SUFFIX: &str = ".nvctl-bak";

/// How a text file was encoded on disk, so we can write it back identically.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf8Bom,
    Utf16Le { bom: bool },
    Utf16Be { bom: bool },
    /// Fallback for non-UTF-8 single-byte files; bytes map 1:1 to chars so it round-trips.
    Latin1,
}

#[derive(Debug, Clone)]
pub struct TextFile {
    pub text: String,
    pub encoding: Encoding,
}

pub fn decode(bytes: &[u8]) -> AppResult<TextFile> {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        let text = std::str::from_utf8(rest)
            .map_err(|_| AppError::InvalidInput("file is not valid UTF-8 text".into()))?
            .to_string();
        return Ok(TextFile { text, encoding: Encoding::Utf8Bom });
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return Ok(TextFile { text: utf16(rest, true)?, encoding: Encoding::Utf16Le { bom: true } });
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return Ok(TextFile { text: utf16(rest, false)?, encoding: Encoding::Utf16Be { bom: true } });
    }
    // BOM-less UTF-16 (e.g. Unity JSON written from .NET): ASCII text has NUL every other byte.
    if bytes.len() >= 4 && bytes.len().is_multiple_of(2) {
        let sample = &bytes[..bytes.len().min(512)];
        let even_nul = sample.iter().step_by(2).filter(|b| **b == 0).count();
        let odd_nul = sample.iter().skip(1).step_by(2).filter(|b| **b == 0).count();
        let half = sample.len() / 2;
        if odd_nul * 10 >= half * 8 && even_nul == 0 {
            return Ok(TextFile { text: utf16(bytes, true)?, encoding: Encoding::Utf16Le { bom: false } });
        }
        if even_nul * 10 >= half * 8 && odd_nul == 0 {
            return Ok(TextFile { text: utf16(bytes, false)?, encoding: Encoding::Utf16Be { bom: false } });
        }
    }
    if bytes.contains(&0) {
        return Err(AppError::InvalidInput("file looks binary, not a text config".into()));
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => Ok(TextFile { text: s.to_string(), encoding: Encoding::Utf8 }),
        Err(_) => Ok(TextFile { text: bytes.iter().map(|b| *b as char).collect(), encoding: Encoding::Latin1 }),
    }
}

fn utf16(bytes: &[u8], le: bool) -> AppResult<String> {
    if !bytes.len().is_multiple_of(2) {
        return Err(AppError::InvalidInput("file is not valid UTF-16 text".into()));
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) })
        .collect();
    String::from_utf16(&units).map_err(|_| AppError::InvalidInput("file is not valid UTF-16 text".into()))
}

pub fn encode(text: &str, enc: Encoding) -> Vec<u8> {
    match enc {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => {
            let mut v = vec![0xEF, 0xBB, 0xBF];
            v.extend_from_slice(text.as_bytes());
            v
        }
        Encoding::Utf16Le { bom } => {
            let mut v = if bom { vec![0xFF, 0xFE] } else { vec![] };
            for u in text.encode_utf16() {
                v.extend_from_slice(&u.to_le_bytes());
            }
            v
        }
        Encoding::Utf16Be { bom } => {
            let mut v = if bom { vec![0xFE, 0xFF] } else { vec![] };
            for u in text.encode_utf16() {
                v.extend_from_slice(&u.to_be_bytes());
            }
            v
        }
        Encoding::Latin1 => text.chars().map(|c| c as u32 as u8).collect(),
    }
}

pub fn read_text(path: &Path) -> AppResult<TextFile> {
    let bytes = fs::read(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => AppError::NotFound(format!("{} does not exist", path.display())),
        std::io::ErrorKind::PermissionDenied => AppError::Permission(format!("cannot read {}", path.display())),
        _ => AppError::Io(e),
    })?;
    decode(&bytes)
}

pub fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(BACKUP_SUFFIX);
    path.with_file_name(name)
}

pub fn has_backup(path: &Path) -> bool {
    backup_path(path).is_file()
}

/// Copies `path` to `<path>.nvctl-bak` unless a backup already exists (the first one is the
/// pristine original and is never overwritten). Returns true if a new backup was made.
pub fn ensure_backup(path: &Path) -> AppResult<bool> {
    let bak = backup_path(path);
    if bak.exists() {
        return Ok(false);
    }
    fs::copy(path, &bak).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => {
            AppError::Permission(format!("cannot create backup next to {}", path.display()))
        }
        _ => AppError::Io(e),
    })?;
    Ok(true)
}

/// Writes via temp file + rename in the same directory, keeping permissions.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> AppResult<()> {
    let dir = path.parent().ok_or_else(|| AppError::InvalidInput("path has no parent directory".into()))?;
    let mut tmp_name = std::ffi::OsString::from(".");
    tmp_name.push(path.file_name().unwrap_or_default());
    tmp_name.push(".nvctl-tmp");
    let tmp = dir.join(tmp_name);
    let result = (|| -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        if let Ok(meta) = fs::metadata(path) {
            let _ = fs::set_permissions(&tmp, meta.permissions());
        }
        fs::rename(&tmp, path)
    })();
    if let Err(e) = result {
        let _ = fs::remove_file(&tmp);
        return Err(match e.kind() {
            std::io::ErrorKind::PermissionDenied => AppError::Permission(format!("cannot write {}", path.display())),
            _ => AppError::Io(e),
        });
    }
    Ok(())
}

/// Restores the original from the backup (the backup file is kept).
pub fn restore_backup(path: &Path) -> AppResult<()> {
    let bak = backup_path(path);
    if !bak.is_file() {
        return Err(AppError::NotFound("no backup exists for this file yet".into()));
    }
    let bytes = fs::read(&bak)?;
    write_atomic(path, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_roundtrip_without_bom() {
        let src = "{ \"a\" : 1 }";
        let bytes = encode(src, Encoding::Utf16Le { bom: false });
        let f = decode(&bytes).unwrap();
        assert_eq!(f.text, src);
        assert_eq!(f.encoding, Encoding::Utf16Le { bom: false });
        assert_eq!(encode(&f.text, f.encoding), bytes);
    }

    #[test]
    fn latin1_and_bom_roundtrip() {
        let bytes = b"caf\xE9=1\r\n".to_vec();
        let f = decode(&bytes).unwrap();
        assert_eq!(f.encoding, Encoding::Latin1);
        assert_eq!(encode(&f.text, f.encoding), bytes);
        let bom = [&[0xEF, 0xBB, 0xBF][..], b"[a]\nb=1\n"].concat();
        let f = decode(&bom).unwrap();
        assert_eq!(f.text, "[a]\nb=1\n");
        assert_eq!(encode(&f.text, f.encoding), bom);
    }

    #[test]
    fn binary_rejected() {
        assert!(decode(&[1, 0, 2, 0, 0, 5, 9]).is_err());
    }

    #[test]
    fn backup_is_made_once() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.ini");
        fs::write(&p, "orig").unwrap();
        assert!(ensure_backup(&p).unwrap());
        write_atomic(&p, b"changed").unwrap();
        assert!(!ensure_backup(&p).unwrap());
        assert_eq!(fs::read_to_string(backup_path(&p)).unwrap(), "orig");
        restore_backup(&p).unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "orig");
    }
}
