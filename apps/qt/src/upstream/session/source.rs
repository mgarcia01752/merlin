/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Original project input ownership over the existing admitted scientific session.
use super::{
    project::{self, Input},
    AdmissionError, ControllerError, MeasuredExperiment, Retained, RetainedResources,
    RetentionBudget, UpstreamController,
};

/// Retains exact measured-plan input after public preflight, before final adoption.
///
/// # Arguments
/// * `plan` - Complete admitted capture/association/replay source, never reconstructed.
/// * `budget` - Existing application counter, including old and candidate owners.
///
/// # Returns
/// A separately charged exact-size byte owner. Its inline guard is counted once
/// by `SessionStorage`'s fixed wrapper; only its boxed bytes are charged here.
/// Typed candidates without original JSON use the public validated exporter.
///
/// # Errors
/// Public export or aggregate admission failure drops only the candidate. No run
/// begins and no previously accepted input, controller or result is modified.
pub(super) fn retain_measured_source(
    plan: &MeasuredExperiment,
    budget: &RetentionBudget,
) -> Result<Retained<Box<[u8]>>, AdmissionError> {
    let exported;
    let bytes = match plan.original_bytes() {
        Some(bytes) => bytes,
        None => {
            exported = plan.to_json().map_err(AdmissionError::Backend)?;
            exported.as_bytes()
        }
    };
    let reservation = budget
        .reserve_resources(RetainedResources {
            payload_bytes: bytes.len(),
            ..Default::default()
        })
        .map_err(AdmissionError::Retention)?;
    Ok(reservation.retain(bytes.into()))
}

/// Immutable, charged scientific owner shared with a finite recovery worker.
/// No scientific payload or allocation is copied by this handle.
pub(crate) struct ProjectSource {
    pub(crate) originals: Option<crate::downstream::workbench::project_load::combined::Document>,
    scientific: Option<ScientificSource>,
}
/// Idle scientific source and its directional spectrum settings.
struct ScientificSource {
    iuc_run_selection: Option<merlin::common::IucRunSelection>,
    spectrum_analyzer: merlin::upstream::SpectrumSettings,
    session: super::SharedSession,
}

impl UpstreamController {
    /// Serializes an idle upstream direction project through public admission.
    ///
    /// # Returns
    /// Complete owned schema-3 bytes with the exact original configuration or
    /// measured plan, actual accepted options and receiver observation policy.
    /// This finite operation must execute off the GUI thread. The returned bytes
    /// are temporary construction data; a caller retaining them must separately
    /// admit their actual capacity under the existing application budget.
    /// No source, run, destination or accepted session state advances.
    ///
    /// # Errors
    /// Busy while execution/another inspector owns the scientific slot, missing
    /// source for unsupported typed-only construction, invalid public project or
    /// serialization/byte limits. Existing results and original inputs survive.
    pub fn project_document(&self) -> Result<Vec<u8>, String> {
        self.inspect_with_source(|simulation, measured| {
            encode_selection(
                encode_scientific(simulation, measured, self.spectrum_analyzer)?,
                self.iuc_run_selection,
            )
        })
        .map_err(|error| format!("{error:?}"))?
    }

    /// Shares the accepted source for off-GUI project serialization.
    /// # Returns
    /// One alias of the existing admitted owner, without cloning science or results.
    /// # Errors
    /// Active execution rejects the request before another source handle is returned.
    pub(crate) fn project_source(&self) -> Result<ProjectSource, String> {
        if self.active.is_some() {
            return Err(format!("{:?}", ControllerError::Busy));
        }
        Ok(ProjectSource {
            originals: None,
            scientific: Some(ScientificSource {
                iuc_run_selection: self.iuc_run_selection,
                spectrum_analyzer: self.spectrum_analyzer,
                session: std::sync::Arc::clone(&self.session),
            }),
        })
    }
}

impl ProjectSource {
    /// Serializes the captured accepted owner using the existing public project contract.
    /// # Returns
    /// Exact validated project bytes; caller runs off-GUI and admits retained output.
    /// # Errors
    /// An active simulation owns the source, original data is missing, or serialization fails.
    pub(crate) fn document(&self) -> Result<Vec<u8>, String> {
        let base = self
            .scientific
            .as_ref()
            .map(ScientificSource::document)
            .transpose()?;
        if let Some(originals) = &self.originals {
            let project = merlin::common::Project::from_bytes(originals.value())
                .map_err(|e| e.to_string())?;
            let inputs = project.measurements().map_err(|e| e.to_string())?;
            return Ok(
                merlin::common::Project::from_measurements(base.as_deref(), &inputs)
                    .map_err(|e| e.to_string())?
                    .original_document()
                    .to_vec(),
            );
        }
        base.ok_or_else(|| "The upstream project is empty.".into())
    }
    /// Captures a non-executable original inventory for Save and restart recovery.
    pub(crate) fn passive(
        originals: crate::downstream::workbench::project_load::combined::Document,
    ) -> Self {
        Self {
            originals: Some(originals),
            scientific: None,
        }
    }
}

impl super::PreparedSession {
    /// Serializes this prepared scientific source before publishing a measured drop.
    pub(crate) fn original_project(&self) -> Result<Vec<u8>, String> {
        ScientificSource {
            iuc_run_selection: self.iuc_run_selection,
            spectrum_analyzer: self.spectrum_analyzer,
            session: self.session.clone(),
        }
        .document()
    }
}

impl ScientificSource {
    fn document(&self) -> Result<Vec<u8>, String> {
        // Only file/preparation workers use this path. UI readers retain try_lock.
        let storage = super::lock(self.session.value());
        let simulation = storage
            .simulation
            .as_ref()
            .ok_or("Upstream scientific session is busy.")?;
        encode_selection(
            encode_scientific(
                simulation,
                storage
                    .measured_source
                    .as_ref()
                    .map(|source| source.value().as_ref()),
                self.spectrum_analyzer,
            )?,
            self.iuc_run_selection,
        )
    }
}

/// Encodes the admitted simulation and its exact measured or configuration source.
fn encode_scientific(
    simulation: &merlin::upstream::Simulation,
    measured: Option<&[u8]>,
    spectrum_analyzer: merlin::upstream::SpectrumSettings,
) -> Result<Vec<u8>, String> {
    if simulation.basic_source().is_some() {
        let project = merlin::common::Project::from_upstream_basic(simulation)
            .map_err(|error| error.to_string())?;
        let project = if spectrum_analyzer.is_default() {
            project
        } else {
            project
                .with_spectrum_analyzer(spectrum_analyzer)
                .map_err(|error| error.to_string())?
        };
        return Ok(project.original_document().to_vec());
    }
    let current;
    let input = match measured {
        Some(source) => Input::Measured(source),
        None => {
            let document = simulation
                .document()
                .ok_or("Upstream project has no retained configuration document.")?;
            current = document.to_json().map_err(|error| error.to_string())?;
            match document.original_bytes() {
                Some(bytes) => {
                    let original = merlin::upstream::ConfigurationDocument::from_json(bytes)
                        .map_err(|error| error.to_string())?;
                    let canonical = original.to_json().map_err(|error| error.to_string())?;
                    if canonical == current {
                        Input::Configuration(bytes)
                    } else {
                        Input::EditedConfiguration {
                            document: current.as_bytes(),
                            original_document: bytes,
                        }
                    }
                }
                None => Input::Configuration(current.as_bytes()),
            }
        }
    };
    project::encode_with_limit(
        input,
        simulation.options(),
        simulation.receiver_observation_policy(),
        spectrum_analyzer,
        crate::shared::project_file::MAX_PROJECT_BYTES,
    )
}

#[cfg(test)]
#[path = "source_tests.rs"]
mod tests;

/// Adds the run selection only for projects saved with an explicit checked set.
fn encode_selection(
    bytes: Vec<u8>,
    selection: Option<merlin::common::IucRunSelection>,
) -> Result<Vec<u8>, String> {
    let Some(selection) = selection else {
        return Ok(bytes);
    };
    merlin::common::Project::from_bytes(&bytes)
        .and_then(|p| p.with_iuc_run_selection(selection))
        .map(|p| p.original_document().to_vec())
        .map_err(|e| e.to_string())
}
