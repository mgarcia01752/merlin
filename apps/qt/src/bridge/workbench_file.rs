/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Native project Open/Save coordinator with validation before adoption.
#[cfg(test)]
use crate::downstream::workbench::project_file::Project;
use crate::downstream::{
    common::constants::{
        MAX_OBSERVATION_OPTIONS_DOCUMENT_BYTES, MAX_RECEIVER_OPTIONS_DOCUMENT_BYTES,
        MAX_SAVE_OPTIONS_PACKET_BYTES,
    },
    workbench::session as workbench_session,
};
#[cfg(test)]
use crate::shared::project_path::{append_destination_suffix, WORKBENCH_FILE_SUFFIX};
use crate::{
    shared::project_path::{self, from_local_uri as path, normalize_destination, ProjectPath},
    shell::Retained,
};
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
#[cfg(test)]
use cxx_qt_lib::QUrl;
use merlin::downstream::MAX_TRANSMISSION_DOCUMENT_BYTES;
use serde_json::json;
use std::path::PathBuf;
mod cmts;
mod combined;
mod drop_batch;
mod drop_downstream;
mod drops;
mod intent;
mod recovery;
#[cxx_qt::bridge]
pub mod bridge {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Carries Qt UTF-16 text across the native bridge.
        type QString = cxx_qt_lib::QString;
        include!("merlin-qt/src/bridge/upstream_session.cxxqt.h");
        /// Identifies the upstream session QObject used by cross-direction file actions.
        type UpstreamSession = crate::bridge::upstream_session::bridge::UpstreamSession;
    }
    extern "RustQt" {
        /// Routes project creation, open, save and recovery from QML.
        #[qobject]
        #[qml_element]
        type WorkbenchFile = super::WorkbenchFileRust;
        /// Opens, previews, exports or applies a guarded downstream CMTS design.
        #[qinvokable]
        fn cmts_wizard(
            self: Pin<&mut WorkbenchFile>,
            action: &QString,
            options: &QString,
            draft: &QString,
        ) -> QString;
        /// Queues local file URLs for guarded measurement admission.
        /// # Safety
        /// The target is a live upstream QObject on the calling Qt thread.
        #[qinvokable]
        unsafe fn drop_files(
            self: Pin<&mut WorkbenchFile>,
            target: *mut UpstreamSession,
            us: bool,
            urls: &QString,
            options: &QString,
        ) -> QString;
        /// Polls a prepared drop without blocking on decoding.
        /// # Safety
        /// The target is the same live upstream QObject on the Qt thread.
        #[qinvokable]
        unsafe fn poll_drop_files(
            self: Pin<&mut WorkbenchFile>,
            target: *mut UpstreamSession,
        ) -> QString;
        /// Cancels before publication.
        #[qinvokable]
        fn cancel_drop_files(self: &WorkbenchFile);
        /// Creates a blank WB and clears the prior Save destination and accepted inputs.
        /// # Returns
        /// Reload metadata with default settings and no configured run or inputs.
        #[qinvokable]
        fn new_workbench(self: Pin<&mut WorkbenchFile>) -> QString;
        /// Captures the actual downstream New target before its dirty decision.
        /// # Returns
        /// Native action/dirty metadata; accepted state stays untouched.
        #[qinvokable]
        fn request_new_project(self: Pin<&mut WorkbenchFile>) -> QString;
        /// Reads only the pending downstream file action's bounded prompt metadata.
        /// # Returns
        /// Native action/dirty tags, without paths, source documents or revisions.
        #[qinvokable]
        fn file_decision(self: &WorkbenchFile) -> QString;
        /// Resolves the previously captured downstream file action.
        /// # Arguments
        /// * `discard`, `cancel` - Explicit dirty-dialog outcomes for this target.
        /// # Returns
        /// Existing adopted editor metadata or error/cancellation, preserving failure state.
        #[qinvokable]
        fn resolve_project(self: Pin<&mut WorkbenchFile>, discard: bool, cancel: bool) -> QString;
        /// Starts background project selection, validation and preparation.
        /// # Returns
        /// Loading status or diagnostic; poll_open alone adopts completion.
        #[qinvokable]
        fn open(self: Pin<&mut WorkbenchFile>) -> QString;
        /// Collects loading progress or adopts the fully prepared result.
        /// # Returns
        /// Bounded metadata; this never waits for a worker.
        #[qinvokable]
        fn poll_open(self: Pin<&mut WorkbenchFile>) -> QString;
        /// Moves a direction-detected project to its actual native upstream owner.
        /// # Arguments
        /// * `target` - Live GUI-thread upstream QObject; no document passes QML.
        /// # Returns
        /// Empty after staging its exact target dirty decision; original error otherwise.
        /// # Safety
        /// Qt supplies a live pointer of the declared registered QObject type,
        /// exclusively borrowed for this synchronous GUI-thread invocation.
        #[qinvokable]
        unsafe fn handoff_upstream(
            self: Pin<&mut WorkbenchFile>,
            target: *mut UpstreamSession,
        ) -> QString;
        /// Requests cooperative cancellation while preserving the current WB.
        #[qinvokable]
        fn cancel_open(self: &WorkbenchFile);
        /// Inspect native combined attachment and pending dirty guards.
        #[qinvokable]
        fn combined_state(self: &WorkbenchFile) -> QString;
        /// End the paired destination after successful explicit creation of a blank project.
        #[qinvokable]
        fn detach_combined(self: Pin<&mut WorkbenchFile>);
        /// Capture or resolve both close guards for an attached combined Workbench.
        #[qinvokable]
        fn combined_close(self: Pin<&mut WorkbenchFile>, action: &QString) -> QString;
        /// Resolve the fully prepared pair, or cancel before either owner changes.
        /// # Safety
        /// Qt supplies a live exclusively borrowed same-thread upstream QObject.
        #[qinvokable]
        unsafe fn resolve_combined(
            self: Pin<&mut WorkbenchFile>,
            target: *mut UpstreamSession,
            discard: bool,
            cancel: bool,
        ) -> QString;
        /// Stage combined Save or an explicit directional export on the file worker.
        /// # Safety
        /// Qt supplies a live exclusively borrowed same-thread upstream QObject.
        #[qinvokable]
        unsafe fn save_combined(
            self: Pin<&mut WorkbenchFile>,
            target: *mut UpstreamSession,
            mode: &QString,
            save_as: bool,
            options: &QString,
        ) -> QString;
        /// Queues a private bundle containing both accepted direction projects.
        /// # Arguments
        /// * `target` - Live same-thread upstream QObject, exclusively borrowed.
        /// * `options` - Existing bounded downstream Save packet and actual observations.
        /// # Returns
        /// Preparing/error status; installation must await completed polling.
        /// # Safety
        /// Qt supplies a live registered upstream QObject on its owning GUI thread.
        #[qinvokable]
        unsafe fn save_update_recovery(
            self: Pin<&mut WorkbenchFile>,
            target: *mut UpstreamSession,
            options: &QString,
        ) -> QString;
        /// Polls the dual-project write or restores both fully admitted native owners.
        /// # Arguments
        /// * `target` - Live same-thread upstream QObject, exclusively borrowed.
        /// # Returns
        /// Preparing, saved, restored or original bounded error metadata.
        /// # Safety
        /// Qt supplies a live registered upstream QObject on its owning GUI thread.
        #[qinvokable]
        unsafe fn poll_update_recovery(
            self: Pin<&mut WorkbenchFile>,
            target: *mut UpstreamSession,
        ) -> QString;
        /// Consumes an optional CLI workbench after the GUI event loop is ready.
        /// # Returns
        /// Background loading metadata or an inactive result; no file chooser.
        #[qinvokable]
        fn startup(self: Pin<&mut WorkbenchFile>) -> QString;
        /// Starts background recovery after an automatic restart.
        /// # Returns
        /// Preparing/error metadata; completed polling atomically adopts both projects.
        /// # Arguments
        /// * `target` - Live same-thread upstream QObject, exclusively borrowed.
        /// # Safety
        /// Qt supplies a live registered upstream QObject on its owning GUI thread.
        #[qinvokable]
        unsafe fn restore_update(
            self: Pin<&mut WorkbenchFile>,
            target: *mut UpstreamSession,
        ) -> QString;
        /// Saves accepted block state and embedded original input bytes atomically.
        /// # Arguments
        /// * `save_as` - True selects a new destination; first Save also prompts.
        /// * `options` - Bounded accepted OCD/receiver/observation settings packet,
        ///   comparison/appearance choices and native runnable readiness.
        /// # Returns
        /// Project path metadata or a diagnostic; no source file is overwritten.
        #[qinvokable]
        fn save(self: Pin<&mut WorkbenchFile>, save_as: bool, options: &QString) -> QString;
    }
}
/// Current explicit workbench destination; project contents stay in Rust-owned sessions.
#[derive(Default)]
pub struct WorkbenchFileRust {
    pub(super) context: crate::downstream::workbench::session::Context,
    cmts_guard: Option<crate::shell::ProjectSnapshot>,
    dropping: Option<drops::Job>,
    path: Option<ProjectPath>,
    combined: Option<crate::downstream::workbench::project_load::combined::Attachment>,
    close_pair_guard: Option<crate::downstream::workbench::project_load::combined::Guards>,
    loader: crate::downstream::workbench::project_load::Loader,
    recovery: Option<Box<Retained<recovery::Job>>>,
    intent: Option<Box<Retained<std::cell::RefCell<intent::Intent>>>>,
}

impl WorkbenchFileRust {
    fn create_blank(&mut self) -> Result<Box<Retained<serde_json::Value>>, String> {
        if self.loader.is_loading() || self.intent.is_some() {
            return Err("Wait for workbench loading to finish.".into());
        }
        let candidate =
            crate::downstream::workbench::project_load::PreparedProject::blank(&self.context)?;
        let adopted = candidate.adopt(&self.context)?;
        self.path = adopted.path;
        Ok(adopted.metadata)
    }

    #[cfg(test)]
    fn save_to(
        &mut self,
        destination: Option<PathBuf>,
        settings: &str,
        receiver: &str,
        verified: bool,
        dark: bool,
    ) -> Result<serde_json::Value, String> {
        validate_project_options(settings, receiver)?;
        let expected = self
            .context
            .application
            .snapshot(crate::shell::Direction::Downstream);
        let candidate = match destination {
            Some(destination) => Some(project_path::admit(
                normalize_destination(destination)?,
                self.context.application.budget(),
            )?),
            None => {
                let current = self.path.as_ref().ok_or("Missing project destination")?;
                if current
                    .value()
                    .to_string_lossy()
                    .ends_with(WORKBENCH_FILE_SUFFIX)
                {
                    None
                } else {
                    Some(project_path::admit(
                        append_destination_suffix(current.value())?,
                        self.context.application.budget(),
                    )?)
                }
            }
        };
        let target = candidate
            .as_ref()
            .or(self.path.as_ref())
            .ok_or("Missing project destination")?;
        let project = Project {
            spectrum_analyzer: Default::default(),
            schema_version: crate::downstream::common::constants::WORKBENCH_SCHEMA_VERSION,
            application: "MERLIN".into(),
            transmission: serde_json::from_str(settings).map_err(|error| error.to_string())?,
            sections: workbench_session::saved_sections(&self.context),
            receiver: serde_json::from_str(receiver).map_err(|error| error.to_string())?,
            comparison_enabled: verified,
            dark,
        };
        project.write(target.value(), &self.context.application)?;
        self.context
            .application
            .acknowledge_save(expected)
            .map_err(|error| format!("{error:?}"))?;
        let result = json!({"saved":true,"path":target.value().to_string_lossy()});
        if let Some(candidate) = candidate {
            self.path = Some(candidate);
        }
        Ok(result)
    }
}

fn validate_project_options(settings: &str, receiver: &str) -> Result<(), String> {
    if settings.len() > MAX_TRANSMISSION_DOCUMENT_BYTES
        || receiver.len() > MAX_RECEIVER_OPTIONS_DOCUMENT_BYTES
    {
        return Err("Project options exceed bounds".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "workbench_file/editor_tests.rs"]
mod editor_tests;
#[cfg(test)]
#[path = "workbench_file/path_tests.rs"]
mod path_tests;
#[cfg(test)]
#[path = "workbench_file/project_consumer_tests.rs"]
mod project_consumer_tests;
#[cfg(target_os = "linux")]
fn recovery_path() -> Result<PathBuf, String> {
    use crate::platform::constants::{NON_OWNER_PERMISSION_BITS, PRIVATE_DIRECTORY_MODE};
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
        .ok_or("No private application state directory.")?;
    let directory = base.join("merlin/update-recovery");
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(PRIVATE_DIRECTORY_MODE)
        .create(&directory)
        .map_err(|error| error.to_string())?;
    let metadata = std::fs::symlink_metadata(&directory).map_err(|error| error.to_string())?;
    if !metadata.is_dir() || metadata.permissions().mode() & NON_OWNER_PERMISSION_BITS != 0 {
        return Err("Update recovery directory must be private.".into());
    }
    Ok(directory.join("workbench.merlin.json"))
}

#[cfg(target_os = "windows")]
fn recovery_path() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or("No private Windows application data directory.")?;
    let directory = base.join("merlin/update-recovery");
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let metadata = std::fs::symlink_metadata(&directory).map_err(|error| error.to_string())?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err("Update recovery must use a normal private directory.".into());
    }
    Ok(directory.join("workbench.merlin.json"))
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn recovery_path() -> Result<PathBuf, String> {
    Err("Automatic update recovery requires a supported installed desktop.".into())
}

impl bridge::WorkbenchFile {
    /// Captures an exact New target without replacing accepted editor state.
    /// # Returns
    /// Bounded dirty-decision metadata or original native admission error.
    pub fn request_new_project(mut self: core::pin::Pin<&mut Self>) -> QString {
        let result = self.as_mut().rust_mut().request_new();
        QString::from(
            result
                .unwrap_or_else(|error| json!({"error":error}))
                .to_string(),
        )
    }

    /// Reads the currently captured native prompt without copying a guard.
    /// # Returns
    /// Action/dirty metadata; no path, scientific document or revision crosses QML.
    pub fn file_decision(&self) -> QString {
        QString::from(self.rust().decision().to_string())
    }

    /// Resolves the actual native target captured before the prompt.
    /// # Arguments
    /// * `discard`, `cancel` - Explicit outcome for the captured revision only.
    /// # Returns
    /// Adopted editor metadata or bounded error/cancellation state.
    pub fn resolve_project(
        mut self: core::pin::Pin<&mut Self>,
        discard: bool,
        cancel: bool,
    ) -> QString {
        let result = self.as_mut().rust_mut().resolve_intent(discard, cancel);
        QString::from(
            result
                .unwrap_or_else(|error| json!({"error":error}))
                .to_string(),
        )
    }
    /// Transfers one complete prepared owner between the existing Qt adapters.
    /// # Arguments
    /// * `target` - Declared registered upstream QObject supplied by the main shell.
    /// # Returns
    /// Empty after same-host staging; null, missing or stale/busy admission rejects
    /// without replacing either accepted direction. No scientific data is copied.
    /// # Safety
    /// The nonnull target must be live on this GUI thread and exclusively borrowed
    /// for the call. Qt's typed QObject invocation and main-shell ownership provide
    /// these conditions. Unsafe code is confined to this presentation interop.
    pub unsafe fn handoff_upstream(
        mut self: core::pin::Pin<&mut Self>,
        target: *mut bridge::UpstreamSession,
    ) -> QString {
        let result = (|| {
            // Qt holds the object throughout the synchronous typed invocation.
            let target =
                unsafe { target.as_mut() }.ok_or("Upstream project target is unavailable.")?;
            let mut target = unsafe { core::pin::Pin::new_unchecked(target) };
            let candidate = self
                .as_mut()
                .rust_mut()
                .loader
                .take_upstream()
                .ok_or("No upstream project is ready for handoff.")?;
            target
                .as_mut()
                .rust_mut()
                .ensure_model()
                .ok_or(crate::shared::presentation::constants::RUNTIME_MODEL_ADMISSION_MESSAGE)?
                .stage_prepared_project(candidate)
        })();
        QString::from(result.err().unwrap_or_default())
    }

    /// Creates an explicit blank WB without saving or overwriting any file.
    /// # Returns
    /// Default settings for editor reload, with no accepted inputs or run options.
    pub fn new_workbench(mut self: core::pin::Pin<&mut Self>) -> QString {
        let result = self.as_mut().rust_mut().create_blank();
        match result {
            Ok(metadata) => QString::from(metadata.value().to_string()),
            Err(error) => QString::from(json!({"error":error}).to_string()),
        }
    }

    /// Starts private recovery export without changing normal Save destinations.
    /// # Arguments
    /// * `target` - Live upstream QObject, exclusively borrowed on its GUI thread.
    /// * `options` - Exact bounded downstream Save packet, including observations.
    /// # Returns
    /// Preparing/error JSON. Only a completed saved response authorizes install.
    /// # Safety
    /// The caller guarantees a live registered upstream QObject on this GUI thread.
    pub unsafe fn save_update_recovery(
        mut self: core::pin::Pin<&mut Self>,
        target: *mut bridge::UpstreamSession,
        options: &QString,
    ) -> QString {
        if options.len() > MAX_SAVE_OPTIONS_PACKET_BYTES as isize {
            return QString::from(
                json!({"error":"Recovery options exceed the packet byte limit."}).to_string(),
            );
        }
        // SAFETY: Qt's declared QObject pointer is borrowed synchronously for this
        // call; neither it nor its model reference crosses the worker boundary.
        let result = unsafe {
            recovery::with_target(&mut self.as_mut().rust_mut(), target, |file, upstream| {
                file.start_recovery_write(
                    upstream,
                    options.to_string().into_bytes(),
                    recovery_path()?,
                )
            })
        };
        recovery::response(result)
    }

    /// Polls recovery and publishes only the complete prepared pair.
    /// # Arguments
    /// * `target` - Live upstream QObject, exclusively borrowed on its GUI thread.
    /// # Returns
    /// Preparing/saved/restored or bounded failure metadata, never scientific buffers.
    /// # Safety
    /// The caller guarantees a live registered upstream QObject on this GUI thread.
    pub unsafe fn poll_update_recovery(
        mut self: core::pin::Pin<&mut Self>,
        target: *mut bridge::UpstreamSession,
    ) -> QString {
        // SAFETY: Same synchronous Qt ownership contract as save_update_recovery.
        let result = unsafe {
            recovery::with_target(&mut self.as_mut().rust_mut(), target, |file, upstream| {
                file.poll_recovery(upstream)
            })
        };
        recovery::response(result)
    }

    /// Starts the one-shot command-line workbench through the normal loader.
    /// # Returns
    /// Loading status, or an inactive document for ordinary desktop startup.
    pub fn startup(mut self: core::pin::Pin<&mut Self>) -> QString {
        let result = match crate::platform::startup::take_workbench() {
            Some(source) => {
                let context = self.rust().context.clone();
                self.as_mut()
                    .rust_mut()
                    .loader
                    .start_requested(&context, source)
            }
            None => json!({"loading":false}),
        };
        QString::from(result.to_string())
    }

    /// Prepares both saved projects without replacing either live native owner.
    /// # Arguments
    /// * `target` - Live same-thread upstream QObject, exclusively borrowed.
    /// # Returns
    /// Preparing/error metadata; polling owns the final guarded transaction.
    /// # Safety
    /// The caller guarantees a live registered upstream QObject on this GUI thread.
    pub unsafe fn restore_update(
        mut self: core::pin::Pin<&mut Self>,
        target: *mut bridge::UpstreamSession,
    ) -> QString {
        // SAFETY: No QObject pointer or GUI reference is retained by the worker.
        let result = unsafe {
            recovery::with_target(&mut self.as_mut().rust_mut(), target, |file, upstream| {
                file.start_recovery_restore(upstream, recovery_path()?)
            })
        };
        recovery::response(result)
    }

    /// Starts background Open without blocking Qt's window-event processing.
    /// # Returns
    /// Loading status or a diagnostic; completion is collected by poll_open.
    pub fn open(mut self: core::pin::Pin<&mut Self>) -> QString {
        if self.rust().intent.is_some() {
            return QString::from(
                json!({"error":"Finish the pending project decision first."}).to_string(),
            );
        }
        let context = self.rust().context.clone();
        QString::from(
            self.as_mut()
                .rust_mut()
                .loader
                .start(&context, None)
                .to_string(),
        )
    }

    /// Collects completed Open and publishes only a fully prepared project.
    /// # Returns
    /// Bounded loading/error/adoption metadata, never capture arrays.
    pub fn poll_open(mut self: core::pin::Pin<&mut Self>) -> QString {
        let (status, prepared) = self.as_mut().rust_mut().loader.poll();
        let result = if let Some(prepared) = prepared {
            self.as_mut()
                .rust_mut()
                .stage_open(prepared)
                .unwrap_or_else(|error| json!({"error":error}))
        } else if status["write_completed"] == true {
            self.as_mut()
                .rust_mut()
                .adopt_saved()
                .unwrap_or_else(|error| json!({"error":error}))
        } else {
            status
        };
        QString::from(result.to_string())
    }

    /// Cancels pending Open without waiting or replacing accepted inputs.
    pub fn cancel_open(&self) {
        self.rust().loader.cancel();
    }

    /// Saves current accepted state without converting samples or depending on source paths.
    /// # Arguments
    /// * `save_as` - Prompt for a new destination even if Save already has one.
    /// * `options` - Bounded accepted OCD/receiver/observation settings packet,
    ///   comparison/appearance choices and native runnable readiness. Scientific
    ///   validation, serialization and I/O execute on the existing file worker.
    /// # Returns
    /// Success/path or explicit error/cancellation, preserving the previous file on failure.
    pub fn save(mut self: core::pin::Pin<&mut Self>, save_as: bool, options: &QString) -> QString {
        if self.rust().loader.is_loading() {
            return QString::from("{\"error\":\"Wait for workbench loading to finish.\"}");
        }
        if options.len() > MAX_SAVE_OPTIONS_PACKET_BYTES as isize {
            return QString::from(
                json!({"error":"Project Save options exceed the packet byte limit."}).to_string(),
            );
        }
        let options = options.to_string().into_bytes();
        let destination = if save_as {
            None
        } else {
            self.rust().path.as_ref().map(|path| path.value().clone())
        };
        let result = self
            .as_mut()
            .rust_mut()
            .queue_save(destination, options)
            .unwrap_or_else(|error| json!({"error":error}));
        QString::from(result.to_string())
    }
}
