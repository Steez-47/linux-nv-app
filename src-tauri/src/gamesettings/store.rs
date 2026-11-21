//! Read/modify/write of a single config file with backup + atomic replace + re-parse check.

use super::{backup, formats};
use crate::error::{AppError, AppResult};
use crate::models::{ConfigEdit, ConfigEntry, ConfigFormat};
use std::path::Path;

pub fn read_entries(path: &Path, format: ConfigFormat) -> AppResult<Vec<ConfigEntry>> {
    let tf = backup::read_text(path)?;
    formats::parse(format, &tf.text)
}

/// Applies `edits` to the file. The text is re-read right before editing (so changes the game
/// made since the UI last looked are kept), the original is backed up once as
/// `<file>.nvctl-bak`, the result is verified to still parse, then swapped in atomically.
pub fn write_edits(path: &Path, format: ConfigFormat, edits: &[ConfigEdit]) -> AppResult<Vec<ConfigEntry>> {
    if edits.is_empty() {
        return read_entries(path, format);
    }
    let tf = backup::read_text(path)?;
    // The file must parse before we touch it, otherwise we can't promise to not make it worse.
    formats::parse(format, &tf.text).map_err(|e| AppError::InvalidInput(format!("refusing to edit a file that does not parse: {e}")))?;
    let new_text = formats::apply_edits(format, &tf.text, edits)?;
    let entries = formats::parse(format, &new_text)
        .map_err(|e| AppError::Other(format!("edit would corrupt the file, nothing written: {e}")))?;
    if new_text == tf.text {
        return Ok(entries);
    }
    backup::ensure_backup(path)?;
    backup::write_atomic(path, &backup::encode(&new_text, tf.encoding))?;
    Ok(entries)
}

pub fn restore(path: &Path, format: ConfigFormat) -> AppResult<Vec<ConfigEntry>> {
    backup::restore_backup(path)?;
    read_entries(path, format)
}
