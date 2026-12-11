/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Retained idle project restoration through existing public scientific owners.
use super::{
    source::retain_measured_source, MeasuredExperiment, MeasuredInputInfo, PreparedSession,
    RetentionBudget,
};
use merlin::common::Project;
use serde::Deserialize;

// The immutable public Project already validates the complete wire contract.
// This projection reads only the measured source needed by the existing owner;
// other fields stay with public admission, without another private schema check.
/// Reads the contents section during upstream session restore.
#[derive(Deserialize)]
struct ProjectEnvelope {
    contents: ProjectContents,
}

/// Selects the input member needed to restore the session's source.
#[derive(Deserialize)]
struct ProjectContents {
    iuc_run_selection: Option<merlin::common::IucRunSelection>,
    input: ProjectInput,
}

/// Distinguishes canonical, Basic and measured inputs during restoration.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum ProjectInput {
    Configuration {},
    BasicOfdma {},
    Measured { document: String },
}

impl PreparedSession {
    /// Restores and retains an already-admitted upstream project while idle.
    ///
    /// The public project supplies the complete scientific session, including
    /// accepted runtime overrides, receiver policy and edited-source provenance.
    /// Configuration documents are never used to rebuild that session. Measured
    /// source is parsed only through its public owner to recover the existing
    /// capture inventory and retain the exact original plan alongside it.
    ///
    /// # Arguments
    /// * `project` - Immutable admitted direction project. Its source owner remains
    ///   the caller's separately charged responsibility during preparation.
    /// * `budget` - Existing application counter, including old and candidate owners.
    ///
    /// # Returns
    /// An idle candidate using existing actual scientific metadata and measured
    /// source retention. No run, source progress, file operation or host adoption
    /// occurs. Temporary public builders retain their existing finite limits;
    /// this does not introduce an aggregate preparation-peak guarantee.
    ///
    /// # Errors
    /// Preserves public project/measurement/JSON diagnostic strings and existing
    /// admission debug diagnostics for retained accounting failures. A wrong
    /// direction rejects through the public project. Failure drops only the
    /// candidate and leaves accepted controllers, reports and project unchanged.
    pub(crate) fn from_project(
        project: &Project,
        budget: &RetentionBudget,
    ) -> Result<Self, String> {
        Self::from_project_with_policy(project, budget, None)
    }

    /// Restores the complete admitted project and optionally changes only execution intent.
    /// # Arguments
    /// * `project`, `budget` - Immutable original inputs and shared retention owner.
    /// * `policy` - New policy validated on a private candidate before adoption.
    /// # Returns
    /// An idle fully admitted replacement, or an error preserving the prior session.
    pub(crate) fn from_project_with_policy(
        project: &Project,
        budget: &RetentionBudget,
        policy: Option<merlin::common::ExecutionPolicy>,
    ) -> Result<Self, String> {
        let mut simulation = project
            .upstream_simulation()
            .map_err(|error| error.to_string())?;
        if let Some(policy) = policy {
            let mut options = simulation.options().clone();
            options.execution_policy = policy;
            simulation
                .set_options(options)
                .map_err(|error| error.to_string())?;
        }
        let envelope: ProjectEnvelope = serde_json::from_slice(project.original_document())
            .map_err(|error| error.to_string())?;
        let (inventory, source) = match envelope.contents.input {
            ProjectInput::Configuration {} | ProjectInput::BasicOfdma {} => (None, None),
            ProjectInput::Measured { document } => {
                let plan = MeasuredExperiment::from_json(document.as_bytes())
                    .map_err(|error| error.to_string())?;
                let inventory = MeasuredInputInfo {
                    ucd_fragments: plan.ucd_fragments.len(),
                    rxmer_captures: plan.rxmer.len(),
                    pre_eq_initial: plan.pre_eq_initial.is_some(),
                    pre_eq_events: plan.pre_eq_events.len(),
                };
                let source =
                    retain_measured_source(&plan, budget).map_err(|error| format!("{error:?}"))?;
                (Some(inventory), Some(source))
            }
        };
        let mut prepared = Self::retain_simulation(simulation, budget, inventory, source)
            .map_err(|error| format!("{error:?}"))?;
        if let Some(selection) = envelope.contents.iuc_run_selection {
            if selection.checked_mask & !prepared.transmit_iuc.available_mask() != 0 {
                return Err("Saved run selection includes an unavailable IUC.".into());
            }
            prepared.iuc_run_selection = Some(selection);
        }
        prepared.spectrum_analyzer = project.spectrum_analyzer();
        Ok(prepared)
    }
}

#[cfg(test)]
#[path = "project_restore_tests.rs"]
mod tests;
