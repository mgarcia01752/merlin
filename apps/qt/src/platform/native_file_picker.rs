/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! OS-native selection only; filesystem access remains in Rust adapters.
const SYNTHETIC_CMTS_RXMER_FILENAME: &str = "synthetic-cmts-rxmer.bin";
const CMTS_RXMER_FILENAME: &str = "cmts-rxmer.bin";

#[cxx::bridge]
mod bridge {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Carries Qt UTF-16 text across the native bridge.
        type QString = cxx_qt_lib::QString;
        include!("platform/native_file_picker.h");
        fn chooseNativeFile(title: &QString) -> QString;
        fn chooseNativeWorkbench(title: &QString) -> QString;
        fn chooseNativeFiles(title: &QString) -> QString;
        fn chooseNativeSave(title: &QString) -> QString;
        fn chooseNativePnm(
            title: &QString,
            collection: bool,
            json: bool,
            name: &QString,
        ) -> QString;
    }
}

/// Runs the OS-native chooser without mixing GTK and Qt event dispatchers.
/// # Arguments
/// * `title` - Native picker title, independent of input interpretation.
/// # Returns
/// Selected file URI, or None on cancellation without changing draft input.
/// # Errors
/// Reports unavailable OS-native picker integration.
pub(crate) fn choose(title: &str) -> Result<Option<String>, String> {
    select(title, false)
}

/// Opens a workbench through the native chooser with an active filename filter.
/// # Arguments
/// * `title` - Main File Open title; never used to determine the filter.
/// # Returns
/// Selected local URI or cancellation; directories remain navigable.
/// # Errors
/// Reports missing integration or chooser failure; content validation stays separate.
pub(crate) fn choose_workbench(title: &str) -> Result<Option<String>, String> {
    select_mode(title, "--native-workbench-picker")
}

/// Selects multiple original inputs through the same isolated OS-native picker.
/// # Arguments
/// * `title` - Native picker title.
/// # Returns
/// At most 64 local URIs; empty means Cancel.
/// # Errors
/// Reports missing native integration or malformed/oversize selection.
pub(crate) fn choose_many(title: &str) -> Result<Vec<String>, String> {
    let selected = select(title, true)?.unwrap_or_default();
    if selected.len() > 262144 {
        return Err("Native selection is too large.".into());
    }
    Ok(selected.lines().map(str::to_owned).collect())
}

/// Opens the OS-native project destination chooser with overwrite confirmation.
/// # Arguments
/// * `title` - User-facing native window title.
/// # Returns
/// Local destination URI or cancellation.
/// # Errors
/// Reports unavailable native integration without a Qt browser fallback.
pub(crate) fn save(title: &str) -> Result<Option<String>, String> {
    select_mode(title, "--native-save-picker")
}

/// Selects an existing parent for a new exclusive output bundle.
/// # Arguments
/// * `title` - Task-specific chooser title; no output is created here.
/// # Returns
/// Local directory URI or None after Cancel.
/// # Errors
/// Missing native integration or malformed chooser output.
pub(crate) fn directory(title: &str) -> Result<Option<String>, String> {
    select_mode(title, "--native-rxmer-folder-picker")
}

/// Selects a PNM save path or collection parent using OS-native presentation.
/// # Arguments
/// * `json` - JSON file filter/default name instead of binary; folders are shared.
/// * `collection` - Select a parent directory for a new collection if true.
/// # Returns
/// Local destination URI or None on Cancel; no output is written by the picker.
/// # Errors
/// Reports unavailable integration or malformed native output.
pub(crate) fn export_rxmer(collection: bool, json: bool) -> Result<Option<String>, String> {
    if collection {
        select_mode("Export RxMER collection", "--native-rxmer-folder-picker")
    } else if json {
        select_mode("Save RxMER JSON", "--native-rxmer-json-picker")
    } else {
        select_mode("Save PNM RxMER", "--native-rxmer-save-picker")
    }
}

/// Chooses a new destination for one accepted source with a provenance-appropriate basename.
/// # Arguments
/// * `synthetic` - Explicit origin from the admitted export sidecar.
/// # Returns
/// A file URI or None when the engineer cancels.
/// # Errors
/// An unavailable native chooser or malformed result.
pub(crate) fn configured_rxmer(synthetic: bool) -> Result<Option<String>, String> {
    let name = if synthetic {
        SYNTHETIC_CMTS_RXMER_FILENAME
    } else {
        CMTS_RXMER_FILENAME
    };
    select_mode_named(
        "Export CMTS RxMER PNM",
        "--native-rxmer-save-picker",
        Some(name),
    )
}

/// Selects a new binary PNM destination for a synthetic downstream profile.
pub(crate) fn cmts_profile() -> Result<Option<String>, String> {
    select_mode_named(
        "Export synthetic modulation profile PNM",
        "--native-rxmer-save-picker",
        Some(merlin::downstream::inputs::profile_export::SYNTHETIC_PROFILE_NAME),
    )
}

fn select(title: &str, multiple: bool) -> Result<Option<String>, String> {
    select_mode(
        title,
        if multiple {
            "--native-file-picker-multiple"
        } else {
            "--native-file-picker"
        },
    )
}
fn select_mode(title: &str, mode: &str) -> Result<Option<String>, String> {
    select_mode_named(title, mode, None)
}

fn select_mode_named(
    title: &str,
    mode: &str,
    name: Option<&str>,
) -> Result<Option<String>, String> {
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut command = std::process::Command::new(&executable);
    command
        .args([mode, title])
        .env_remove("MERLIN_NATIVE_OPEN_DIRECTORY");
    if let Some(name) = name {
        command.arg(name);
    }
    if !matches!(
        mode,
        "--native-save-picker"
            | "--native-rxmer-save-picker"
            | "--native-rxmer-folder-picker"
            | "--native-rxmer-json-picker"
    ) {
        if let Some(directory) = crate::platform::example_directory::locate(&executable) {
            command.env("MERLIN_NATIVE_OPEN_DIRECTORY", directory);
        }
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // The child's stdout is the selection protocol. Keep Shell fallback
        // diagnostics on the desktop process's stderr.
        command.stderr(std::process::Stdio::inherit());
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW for the helper.
    }
    let output = command
        .output()
        .map_err(|error| format!("Cannot open OS-native file picker: {error}"))?;
    if !output.status.success() {
        return Err("OS-native file picker did not complete successfully.".into());
    }
    let selected = String::from_utf8(output.stdout)
        .map_err(|_| "OS-native file picker returned an invalid URI.".to_string())?;
    if let Some(error) = selected.strip_prefix("ERROR: ") {
        return Err(error.into());
    }
    if selected.is_empty() {
        return Ok(None);
    }
    Ok(Some(selected))
}

/// Handles the internal native-picker process before any Qt application exists.
/// # Arguments
/// * `title` - Bounded picker title supplied by the parent application.
/// * `multiple` - Whether the native dialog permits multiple selected files.
/// * `save` - Select a destination and confirm overwriting through GTK.
/// * `workbench` - Filter the main Open chooser to *.merlin.json.
/// * `pnm` - RxMER measurement save workflow.
/// * `folder` - Choose a collection parent directory.
/// * `json` - Use the decoded JSON filename filter.
/// # Returns
/// Writes only a URI, empty cancellation or error marker to the internal pipe.
/// GTK owns transient selection; no input bytes or scientific data are processed.
pub(crate) fn run_helper(
    title: &str,
    multiple: bool,
    save: bool,
    workbench: bool,
    pnm: bool,
    folder: bool,
    json: bool,
) {
    use std::io::Write;
    let selected = if title.len() <= 512 {
        if pnm {
            let requested = std::env::args().nth(3);
            let name = match requested.as_deref() {
                Some(
                    name @ (SYNTHETIC_CMTS_RXMER_FILENAME
                    | CMTS_RXMER_FILENAME
                    | merlin::downstream::inputs::profile_export::SYNTHETIC_PROFILE_NAME),
                ) if !json => name,
                _ if json => "merlin_rxmer_designed.json",
                _ => "merlin_rxmer_designed.bin",
            };
            bridge::chooseNativePnm(
                &cxx_qt_lib::QString::from(title),
                folder,
                json,
                &name.into(),
            )
            .to_string()
        } else if save {
            bridge::chooseNativeSave(&cxx_qt_lib::QString::from(title)).to_string()
        } else if workbench {
            bridge::chooseNativeWorkbench(&cxx_qt_lib::QString::from(title)).to_string()
        } else if multiple {
            bridge::chooseNativeFiles(&cxx_qt_lib::QString::from(title)).to_string()
        } else {
            bridge::chooseNativeFile(&cxx_qt_lib::QString::from(title)).to_string()
        }
    } else {
        "ERROR: Native picker title is too long.".into()
    };
    let _ = std::io::stdout().write_all(selected.as_bytes());
}
