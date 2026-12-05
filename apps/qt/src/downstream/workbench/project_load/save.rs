/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Save reuses the existing single-flight file transport and accepted roots.
use super::*;
use crate::shell::{ApplicationSessions, Direction, ProjectSnapshot};

/// Bounded accepted editor settings packet, never a second scientific model.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SaveOptions {
    #[serde(default)]
    pub(crate) spectrum_analyzer: merlin::downstream::SpectrumSettings,
    pub(crate) settings: String,
    pub(crate) receiver: String,
    pub(crate) observations: String,
    pub(crate) verified: bool,
    pub(crate) dark: bool,
    pub(crate) runnable: bool,
}

/// Actual accepted section owner and original native revision held by the worker.
pub(crate) struct SaveRequest {
    pub(crate) options: Box<Retained<Vec<u8>>>,
    pub(crate) sections: super::super::session::SectionSnapshot,
    pub(crate) path: Option<ProjectPath>,
    pub(crate) expected: ProjectSnapshot,
    pub(crate) application: ApplicationSessions,
}

/// Successful write awaiting exact GUI-thread acknowledgement and path adoption.
pub(crate) struct Saved {
    pub(crate) path: ProjectPath,
    pub(crate) expected: ProjectSnapshot,
}

impl SaveOptions {
    /// Serializes exact accepted editor settings through the normal Save contract.
    /// # Arguments
    /// * `sections` - Actual immutable accepted sections, retaining original bytes.
    /// # Returns
    /// Public schema-3 bytes for runnable state or legacy partial-editor bytes.
    /// # Errors
    /// Existing editor/public/observation validation or byte-ceiling failure.
    pub(crate) fn encode(
        self,
        sections: super::super::session::SectionSnapshot,
    ) -> Result<Vec<u8>, String> {
        let Self {
            spectrum_analyzer,
            settings,
            receiver,
            observations,
            verified,
            dark,
            runnable,
        } = self;
        let project = Project {
            spectrum_analyzer,
            schema_version: crate::downstream::common::constants::WORKBENCH_SCHEMA_VERSION,
            application: "MERLIN".into(),
            transmission: serde_json::from_str(&settings).map_err(|error| error.to_string())?,
            sections,
            receiver: serde_json::from_str(&receiver).map_err(|error| error.to_string())?,
            comparison_enabled: verified,
            dark,
        };
        project.validate()?;
        let bytes = if runnable {
            let observations: Option<merlin::downstream::FullLoopObservationInput> =
                serde_json::from_str(&observations).map_err(|error| error.to_string())?;
            crate::downstream::workbench::project_envelope::encode_runnable(
                &project,
                observations.as_ref(),
            )?
        } else {
            serde_json::to_vec_pretty(&project).map_err(|error| error.to_string())?
        };
        if bytes.len() > MAX_PROJECT_BYTES {
            return Err("Workbench exceeds 144 MiB.".into());
        }
        Ok(bytes)
    }
}

impl Loader {
    /// Queues one exact revision's validation, serialization and atomic write.
    /// # Arguments
    /// * `request` - Immutable accepted sections, options and an optional existing target.
    /// # Returns
    /// Existing file-worker progress; only later GUI acknowledgement marks clean.
    /// Dispatched atomic Save is not cancelled by the Open cancellation control.
    /// # Errors
    /// Transport/spawn or queued validation/write error leaves old accepted data,
    /// destination and dirty state unchanged; original sources remain protected.
    pub(crate) fn start_save(&mut self, request: SaveRequest) -> Value {
        let budget = request.application.budget().clone();
        let status = self.start_candidate(&budget, move |_, _| {
            let path = match request.path {
                Some(path) => path,
                None => {
                    let Some(uri) =
                        crate::platform::native_file_picker::save("Save MERLIN Workbench")?
                    else {
                        return Ok(None);
                    };
                    let local = project_path::from_local_uri(&uri)?;
                    project_path::admit(
                        project_path::normalize_destination(local)?,
                        request.application.budget(),
                    )?
                }
            };
            let options: SaveOptions = serde_json::from_slice(request.options.value())
                .map_err(|error| error.to_string())?;
            let bytes = options.encode(request.sections)?;
            if request.application.snapshot(Direction::Downstream) != request.expected {
                return Err("The downstream project changed before writing.".into());
            }
            if crate::platform::input_file::is_original(&request.application, path.value()) {
                return Err("Project Save cannot overwrite an imported original input.".into());
            }
            let reservation = request
                .application
                .budget()
                .reserve_resources(RetainedResources {
                    payload_bytes: std::mem::size_of::<Retained<Saved>>(),
                    ..Default::default()
                })
                .map_err(|_| "The session retained-data limit would be exceeded.".to_owned())?;
            crate::shared::project_file::write_bytes(path.value(), &bytes)?;
            Ok(Some(LoadCandidate::Saved(Box::new(reservation.retain(
                Saved {
                    path,
                    expected: request.expected,
                },
            )))))
        });
        if status["loading"] == true {
            if let Some(job) = self.job.as_mut() {
                job.saving = true;
            }
            return self.status();
        }
        status
    }
}
