/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Immediate IUC selection through the same background plan/project adoption as Simulation Control.
use super::{drafts::Outcome, simulation_setup::Purpose, Model};
use crate::{shell::RetentionBudget, upstream::PreparedSession};
use merlin::upstream::{inputs::MeasuredExperiment, Simulation};
use serde_json::Value;

impl Model {
    pub(super) fn ensure_transmit_iuc_idle(&self) -> Result<(), String> {
        self.ensure_configuration_idle()?;
        self.ensure_project_intent_available()?;
        if self.draft.as_ref().is_some_and(|draft| {
            Some(draft.value().base) == self.key
                && matches!(
                    self.draft_outcome,
                    Outcome::Editing | Outcome::Pending | Outcome::Rejected
                )
        }) {
            return Err(
                "Finish the upstream configuration edit before choosing a transmit IUC.".into(),
            );
        }
        Ok(())
    }

    /// Projects the accepted transmitting IUC even while a worker owns the source.
    /// # Returns
    /// A transient, bounded selector model with native profile labels and idle editability.
    pub(super) fn transmit_iuc_state(&self) -> Value {
        if !self.current() {
            return crate::upstream::transmit_iuc::Inventory::default().display(false);
        }
        let mut view = self
            .transmit_iuc
            .display(self.ensure_transmit_iuc_idle().is_ok());
        let selection = self.batch_selection();
        view["checked_mask"] = selection.mask.into();
        view["payload_scope"] = serde_json::json!(selection.scope);
        view
    }

    /// Stages a synthetic single-CM transmitting IUC without advancing the source.
    /// # Arguments
    /// * `requested` - Exact advertised IUC from the primary workbench selector.
    /// # Returns
    /// Unit for an unchanged choice or queued replacement. Poll commits a new
    /// revision and its payload plan together after scientific and budget admission.
    /// # Errors
    /// Unavailable choices, active runs, open drafts or rejected candidates preserve
    /// the accepted project, its last valid preview and any previous observations.
    pub(crate) fn select_transmit_iuc(&mut self, requested: i32) -> Result<(), String> {
        self.ensure_transmit_iuc_idle()?;
        let expected = self
            .key
            .filter(|_| self.current())
            .ok_or("Load an upstream workbench first.")?;
        let iuc = u8::try_from(requested).map_err(|_| "Invalid upstream IUC.")?;
        if !self.transmit_iuc.available(iuc) {
            return Err(format!(
                "IUC {iuc} is unavailable for this CM assignment and grant."
            ));
        }
        if self.transmit_iuc.selected == Some(iuc) {
            return Ok(());
        }
        self.queue_setup_pair(expected, iuc, None, Purpose::ExistingControl)
    }
}

pub(super) fn prepare_selection(
    simulation: &Simulation,
    measured: Option<&[u8]>,
    iuc: merlin::upstream::IntervalUsageCode,
    policy: merlin::common::ExecutionPolicy,
    budget: &RetentionBudget,
) -> Result<PreparedSession, String> {
    let mut options = simulation.options().clone();
    options.execution_policy = policy;
    let observations = simulation.receiver_observation_policy();
    let prepared = if let Some(bytes) = measured {
        let plan = MeasuredExperiment::from_json(bytes)
            .and_then(|plan| plan.with_synthetic_transmit_iuc(iuc))
            .map_err(|error| error.to_string())?;
        PreparedSession::from_measured_with_options(plan, Some(options), observations, budget)
    } else {
        let document = simulation
            .document()
            .ok_or("No editable upstream schedule is available.")?;
        let edited = document
            .with_synthetic_transmit_iuc(iuc)
            .map_err(|error| error.to_string())?;
        let basic = simulation
            .basic_source()
            .map(|source| source.with_selected_iuc(iuc))
            .transpose()
            .map_err(super::basic_diagnostic)?;
        PreparedSession::from_edited_document(edited, basic.as_ref(), options, observations, budget)
    };
    prepared.map_err(|error| match error {
        crate::upstream::AdmissionError::Backend(error) => {
            super::execution_control::planning_error(error, policy)
        }
        other => format!("{other:?}"),
    })
}

#[cfg(test)]
#[path = "transmit_iuc_tests.rs"]
mod tests;
