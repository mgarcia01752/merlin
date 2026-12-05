/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Two-direction preparation on the file worker and a single native publication.
use super::*;
use crate::{
    shared::update_recovery::OriginalPath,
    shell::{ApplicationSessions, Direction, ProjectSnapshot},
    upstream::workbench::{MeasurementProject, Model as UpstreamModel},
};
use merlin::common::{CombinedProject, ProjectDirection};

/// Couples both directions' expected revisions for atomic project replacement.
pub(crate) type Guards = (ProjectSnapshot, ProjectSnapshot);
/// Shares budgeted project bytes across preparation and installation.
pub(crate) type Document = Arc<Retained<Vec<u8>>>;

pub(crate) fn guards(application: &ApplicationSessions) -> Guards {
    (
        application.snapshot(Direction::Downstream),
        application.snapshot(Direction::Upstream),
    )
}
pub(crate) fn unchanged(old: ProjectSnapshot, current: ProjectSnapshot) -> bool {
    old.key == current.key && old.revision == current.revision
}
pub(crate) fn document(bytes: Vec<u8>, budget: &RetentionBudget) -> Result<Document, String> {
    let charge = RetainedResources {
        payload_bytes: std::mem::size_of::<Retained<Vec<u8>>>() + bytes.capacity(),
        shared_roots: 1,
        ..Default::default()
    };
    Ok(Arc::new(
        budget
            .reserve_resources(charge)
            .map_err(|e| format!("{e:?}"))?
            .retain(bytes),
    ))
}

/// The two original documents are retained for lossless export of unchanged components.
pub(crate) struct Attachment {
    pub(crate) recovery_dirty: bool,
    pub(crate) path: Option<ProjectPath>,
    pub(crate) documents: (Document, Document),
    pub(crate) baseline: Guards,
}
/// Holds both prepared sessions and their attachment until commit.
pub(crate) struct Prepared {
    pub(crate) expected: Guards,
    attachment: Attachment,
    downstream: PreparedProject,
    upstream: MeasurementProject,
    old_paths: Box<Retained<Vec<OriginalPath>>>,
    _guard: Retained<()>,
}
impl Prepared {
    pub(super) fn prepare(
        bytes: &[u8],
        path: Option<ProjectPath>,
        app: &ApplicationSessions,
        expected: Guards,
        sections: Snapshot,
    ) -> Result<Self, String> {
        if app.active().is_some() {
            return Err("Stop the active simulation before opening a combined Workbench.".into());
        }
        let budget = app.budget();
        let fixed = budget
            .reserve_resources(RetainedResources {
                payload_bytes: std::mem::size_of::<Self>(),
                ..Default::default()
            })
            .map_err(|e| format!("{e:?}"))?
            .retain(());
        let pair = CombinedProject::from_bytes(bytes).map_err(|e| e.to_string())?;
        let down = pair.component(ProjectDirection::Downstream);
        let up = pair.component(ProjectDirection::Upstream);
        let original_ds = document(down.original_document().to_vec(), budget)?;
        let original_us = document(up.original_document().to_vec(), budget)?;
        let decoded = super::super::project_envelope::decode(down.original_document())?;
        let downstream = PreparedProject::prepare_with_plan(
            decoded.project,
            None,
            app,
            expected.0.key,
            sections,
            MetadataKind::Opened,
            decoded.public_plan,
        )?;
        let receiver = downstream
            .models
            .receiver
            .as_ref()
            .ok_or("Missing downstream receiver")?;
        if !receiver.check_prepared_target(budget)? {
            return Err("The downstream component is not ready to run.".into());
        }
        let upstream = MeasurementProject::restore(&up, budget)?;
        Ok(Self {
            expected,
            attachment: Attachment {
                recovery_dirty: false,
                path,
                documents: (original_ds, original_us),
                baseline: expected,
            },
            downstream,
            upstream,
            old_paths: app.snapshot_input_paths()?,
            _guard: fixed,
        })
    }

    /// Commit the two prepared owners only after validating both original dirty/revision guards.
    pub(crate) fn adopt(
        mut self,
        context: &Context,
        target: &mut UpstreamModel,
        discard: bool,
    ) -> Result<(Attachment, Value), String> {
        let app = &context.application;
        target.ensure_recovery_target(app)?;
        target.recovery_source()?;
        if !discard && (self.expected.0.dirty || self.expected.1.dirty) {
            return Err("Confirm replacement of the edited Workbench configurations.".into());
        }
        let paths = app.prepare_input_paths(Vec::new())?;
        let selected = app.selected_direction();
        let adopted = self.downstream.adopt_transaction(context, |ready| {
            if !ready {
                return Err("The downstream component is not ready to run.".into());
            }
            let keys = app
                .restore_projects(
                    self.expected,
                    (true, self.upstream.session.is_some()),
                    (false, false),
                    selected,
                    paths,
                    self.old_paths.value(),
                )
                .map_err(|e| format!("{e:?}"))?;
            target.attach_measurements(Some(self.upstream), None, keys.1);
            Ok(keys.0)
        })?;
        self.attachment.baseline = guards(app);
        Ok((self.attachment, adopted.metadata.value().clone()))
    }
}
