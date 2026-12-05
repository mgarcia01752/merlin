/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Prepared upstream drop or restored measurement inventory; no inferred run configuration.
use super::{captures, Model, PreparedSession};
use crate::downstream::workbench::project_load::combined::{document, Document};
use crate::shell::{Direction, ProjectSnapshot, Retained, RetainedResources, RetentionBudget};
use merlin::common::{
    admission::{MeasurementInput, MeasurementKind},
    Project,
};

/// Original inspection project, optional actual controller and its last passive page.
pub(crate) struct MeasurementProject {
    pub(crate) session: Option<PreparedSession>,
    pub(crate) originals: Option<Document>,
    pub(super) view: Option<Retained<captures::CaptureDisplay>>,
    pub(super) inventory: Option<Retained<serde_json::Value>>,
}

impl MeasurementProject {
    /// Restores a regular session or reopens the exact original measurement inventory.
    pub(crate) fn restore(project: &Project, budget: &RetentionBudget) -> Result<Self, String> {
        if !project.is_measurement_project() {
            return Ok(Self::configured(PreparedSession::from_project(
                project, budget,
            )?));
        }
        let inputs = project.measurements().map_err(|e| e.to_string())?;
        let base = project
            .measurement_base()
            .map(Project::from_bytes)
            .transpose()
            .map_err(|e| e.to_string())?;
        let session = base
            .as_ref()
            .map(|p| PreparedSession::from_project(p, budget))
            .transpose()?;
        Self::prepare(session, project, &inputs, budget)
    }

    /// Wraps an admitted executable session with no passive files.
    pub(crate) fn configured(session: PreparedSession) -> Self {
        Self {
            session: Some(session),
            originals: None,
            view: None,
            inventory: None,
        }
    }

    /// Prepares the latest independently inspectable family through the original viewer.
    pub(crate) fn prepare(
        session: Option<PreparedSession>,
        project: &Project,
        inputs: &[MeasurementInput],
        budget: &RetentionBudget,
    ) -> Result<Self, String> {
        let view = inputs
            .iter()
            .rev()
            .find_map(|m| family(m.kind).map(|f| (f, m)))
            .map(|(f, m)| display(f, m, budget))
            .transpose()?;
        let files = inputs
            .iter()
            .enumerate()
            .filter_map(|(index, input)| {
                let family = family(input.kind)?;
                Some(serde_json::json!({
                    "index": index,
                    "family": family.tag(),
                    "name": input.delivery.name(),
                    "type": input.kind,
                }))
            })
            .collect();
        let inventory = serde_json::Value::Array(files);
        let resources = crate::downstream::inputs::retention::json_children(&inventory)?;
        let inventory = Some(crate::downstream::inputs::retention::admit_model(
            inventory, resources, budget,
        )?);
        Ok(Self {
            session,
            originals: Some(document(project.original_document().to_vec(), budget)?),
            view,
            inventory,
        })
    }

    /// Prepares explicit replay and scientific execution only from an admitted measured document.
    pub(crate) fn from_drop(
        inputs: &[MeasurementInput],
        base: Option<&[u8]>,
        budget: &RetentionBudget,
    ) -> Result<Self, String> {
        let mut executable = base.map(Vec::from);
        if executable.is_none() {
            if let Some(plan) = inputs.iter().find_map(|m| m.plan.as_deref()) {
                let session = PreparedSession::from_measured(
                    plan.clone(),
                    super::observation_policy::instruments()?,
                    budget,
                )
                .map_err(|e| format!("{e:?}"))?;
                // Use the existing session exporter to preserve the explicit scientific plan.
                executable = Some(session.original_project()?);
            }
        }
        let saved =
            Project::from_measurements(executable.as_deref(), inputs).map_err(|e| e.to_string())?;
        Self::restore(&saved, budget)
    }
}

/// Preflights a configuration edit against the full original inventory on its preparation worker.
pub(super) fn validate_edit(
    candidate: PreparedSession,
    originals: Option<&Document>,
) -> Result<PreparedSession, String> {
    if let Some(originals) = originals {
        let project = Project::from_bytes(originals.value()).map_err(|error| error.to_string())?;
        let inputs = project.measurements().map_err(|error| error.to_string())?;
        Project::from_measurements(Some(&candidate.original_project()?), &inputs)
            .map_err(|error| error.to_string())?;
    }
    Ok(candidate)
}

pub(super) fn display(
    family: captures::Family,
    m: &MeasurementInput,
    budget: &RetentionBudget,
) -> Result<Retained<captures::CaptureDisplay>, String> {
    let bytes = m.delivery.bytes();
    let reserved = budget
        .reserve_resources(RetainedResources {
            payload_bytes: bytes.len() + std::mem::size_of::<Retained<Box<[u8]>>>(),
            ..Default::default()
        })
        .map_err(|e| format!("{e:?}"))?;
    captures::Request::Load {
        family,
        bytes: reserved.retain(bytes.into()),
    }
    .prepare(budget)
}
pub(super) fn family(kind: MeasurementKind) -> Option<captures::Family> {
    use MeasurementKind::*;
    match kind {
        UpstreamRxmer => Some(captures::Family::Rxmer),
        AppliedBank | LastUpdate => Some(captures::Family::PreEq),
        Ucd => Some(captures::Family::Ucd),
        _ => None,
    }
}

impl Model {
    /// Attaches guarded input edits to one idle direction; the destination and sibling survive.
    pub(crate) fn install_drop(
        &mut self,
        expected: ProjectSnapshot,
        candidate: MeasurementProject,
    ) -> Result<(), String> {
        self.ensure_project_intent_available()?;
        if self.application.snapshot(Direction::Upstream) != expected {
            return Err("The upstream project changed during the drop.".into());
        }
        let key = self
            .application
            .configure_idle_upstream_if(expected.key, candidate.session.is_some())
            .map_err(|e| format!("{e:?}"))?;
        self.install_session(key, candidate.session);
        self.clear_project_views();
        self.drop_originals = candidate.originals;
        self.capture = candidate.view;
        self.drop_inventory = candidate.inventory;
        self.project.created_blank = Some(key);
        Ok(())
    }
}
