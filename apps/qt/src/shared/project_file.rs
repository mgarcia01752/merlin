/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Bounded atomic byte writing shared by native project adapters.
//!
//! Extracted from downstream `Project::write` at MERLIN revision 4b18caf84d27.
//! Scientific validation, serialization and the host-wide original-input registry
//! guard remain caller responsibilities and must complete before this writer runs.

use std::{fs, io::Write, path::Path};

/// Existing desktop project transport ceiling: 144 MiB, with one MiB = 1024² bytes.
/// This bounds serialized project output, independently of scientific validation.
pub(crate) const MAX_PROJECT_BYTES: usize = 144 * 1024 * 1024;

/// Direction-tagged project wire schema, admitted by `merlin::common::Project`.
/// Legacy partial downstream editors retain their separately owned schema 1/2.
pub(crate) const PROJECT_SCHEMA_VERSION: u32 = 3;

/// Writes already-validated project bytes through an exclusive sibling file.
///
/// The caller must first validate the complete scientific project and reject
/// destinations protected by the host-wide original-input registry. This helper
/// neither parses bytes nor has access to that registry. Callers retain ownership
/// of the borrowed bytes throughout this synchronous operation.
///
/// # Arguments
/// * `path` - Explicit user-selected project destination, checked by the caller's
///   original-input guard before invocation.
/// * `bytes` - Complete serialized project bytes, at most `MAX_PROJECT_BYTES`.
///
/// # Returns
/// Unit after writing, syncing the sibling file and atomically renaming it to the
/// destination. Existing regular contents are untouched until rename succeeds.
/// The parent directory is not separately synced, matching the existing writer.
///
/// # Errors
/// Rejects oversized output and existing nonregular destinations, including
/// symlinks and dangling symlinks. Returns clock/filesystem errors as strings.
/// Failed writes remove only the sibling created by this call; a pre-existing
/// sibling is never removed. Failed rename preserves the previous destination.
pub(crate) fn write_bytes(path: &Path, bytes: &[u8]) -> Result<(), String> {
    write_bytes_with_limit(path, bytes, MAX_PROJECT_BYTES)
}

/// Writes a private multi-project recovery bundle through the same atomic writer.
/// # Arguments
/// * `path`, `bytes` - Platform-private destination and fully validated bundle bytes.
/// * `maximum_bytes` - Separate combined-bundle policy; single projects keep their cap.
/// # Returns
/// Unit after sync/rename; the caller preserves original-input protection.
/// # Errors
/// Oversized output, nonregular target or original sibling filesystem failure.
pub(crate) fn write_recovery_bytes(
    path: &Path,
    bytes: &[u8],
    maximum_bytes: usize,
) -> Result<(), String> {
    if bytes.len() > maximum_bytes {
        return Err("Update recovery exceeds its combined byte limit.".into());
    }
    write_bytes_with_limit(path, bytes, maximum_bytes)
}

fn write_bytes_with_limit(path: &Path, bytes: &[u8], maximum_bytes: usize) -> Result<(), String> {
    stage_bytes(path, bytes, maximum_bytes)?.publish(path)
}

/// Synced exclusive sibling. Dropping it on cancellation or a stale revision removes it.
pub(crate) struct StagedFile(std::path::PathBuf);
impl StagedFile {
    pub(crate) fn path_bytes(&self) -> usize {
        self.0.capacity()
    }
    pub(crate) fn publish(mut self, path: &Path) -> Result<(), String> {
        fs::rename(&self.0, path).map_err(|error| error.to_string())?;
        self.0.clear();
        Ok(())
    }
}
impl Drop for StagedFile {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() {
            let _ = fs::remove_file(&self.0);
        }
    }
}

/// Stage validated bytes off the GUI thread for a later guarded atomic rename.
pub(crate) fn stage_bytes(
    path: &Path,
    bytes: &[u8],
    maximum_bytes: usize,
) -> Result<StagedFile, String> {
    if bytes.len() > maximum_bytes {
        return Err("Workbench exceeds 144 MiB.".into());
    }
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if !metadata.file_type().is_file() {
                return Err("Choose a regular project destination.".into());
            }
        }
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound {
                return Err(error.to_string());
            }
        }
    }
    let temporary = path.with_file_name(format!(
        ".merlin-save-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_nanos()
    ));
    stage_sibling(&temporary, bytes)
}

#[cfg(test)]
fn write_sibling(path: &Path, temporary: &Path, bytes: &[u8]) -> Result<(), String> {
    stage_sibling(temporary, bytes)?.publish(path)
}

fn stage_sibling(temporary: &Path, bytes: &[u8]) -> Result<StagedFile, String> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)
        .map_err(|error| error.to_string())?;
    let staged = StagedFile(temporary.to_owned());
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    result.map_err(|error| error.to_string())?;
    Ok(staged)
}

#[cfg(test)]
#[path = "project_file_tests.rs"]
mod tests;
