/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Direction-specific Qt ownership over the existing public upstream controller.
mod acquisition;
mod captures;
mod configuration_view;
mod configured_rxmer_export;
mod drafts;
mod drop_inputs;
mod wizard;
pub(crate) use drop_inputs::MeasurementProject;
mod execution_control;
mod execution_view;
mod grid;
mod grid_view;
mod history;
mod instrument_view;
mod instruments;
mod iuc_batch;
mod measured_view;
mod observation_policy;
mod preparation;
mod presentation;
mod project;
mod simulation_setup;
mod transmit_iuc;
pub(crate) use captures::MAX_DESIGN_OUTPUT_NAME_CHARACTERS;
pub(crate) use captures::{Family as CaptureFamily, MAX_CAPTURE_FAMILY_CHARACTERS};
pub(crate) use drafts::{MAX_DRAFT_CHANGE_BYTES, MAX_DRAFT_ID_CHARACTERS};
pub(crate) use grid_view::MAX_GRID_REQUEST_BYTES;
pub(crate) use instrument_view::MAX_INSTRUMENT_KIND_CHARACTERS;
pub(crate) use project::Opened as PreparedProject;

use crate::shared::{
    presentation::constants::WORKER_FAILURE_ADMISSION_MESSAGE, worker_failure::WorkerFailure,
};
use crate::shell::{
    ApplicationSessions, Direction, Retained, RetainedResources, RetentionError, RunToken,
    SessionKey, WorkerStatus,
};
use crate::upstream::{
    ControllerEvent, PreparedRun, PreparedSession, RetainedReport, UpstreamControl,
    UpstreamController,
};
use merlin::upstream::{RunControl, RunStatus};
use preparation::{Pending, Prepared};

// Application input and UI diagnostic policies; neither is a normative PHY limit.
pub(crate) const MAX_CONFIGURATION_BYTES: usize = 16 * 1024 * 1024;

// Report data and one terminal have separate identities and share bounded transport.
const RUN_COMPLETION_CAPACITY: usize = 2;

/// Existing finite passive-query lifecycle shared by grid and instrument views.
#[derive(Clone, Copy, Default)]
enum ObservationStatus {
    #[default]
    Unavailable,
    Loading,
    Ready,
    Rejected,
    Cancelled,
}

/// GUI-thread upstream owner; preparations and execution never block Qt polling.
pub(crate) struct Model {
    application: ApplicationSessions,
    controller: Option<UpstreamController>,
    pending: Option<Pending>,
    wizard_state: wizard::State,
    preparation_cancelled: bool,
    key: Option<SessionKey>,
    accepted_rxmer: bool,
    transmit_iuc: super::transmit_iuc::Inventory,
    report: Option<(RunToken, RetainedReport)>,
    // A failed new worker must never make a previous run current again.
    last_dispatched_run: Option<RunToken>,
    history: Option<history::Archive>,
    error: WorkerFailure,
    draft: Option<drafts::SharedDraft>,
    draft_outcome: drafts::Outcome,
    drop_inventory: Option<Retained<serde_json::Value>>,
    drop_originals: Option<crate::downstream::workbench::project_load::combined::Document>,
    capture: Option<Retained<captures::CaptureDisplay>>,
    designer: Option<Retained<captures::CaptureDisplay>>,
    grid: Option<(SessionKey, Retained<grid::Display>)>,
    grid_status: ObservationStatus,
    grid_sequence: u64,
    instrument: Option<instrument_view::Observation>,
    instrument_status: ObservationStatus,
    instrument_sequence: u64,
    project: project::Files,
    execution_plan: Option<(SessionKey, merlin::common::ExecutionPlan)>,
    batch_policy: Option<merlin::common::ExecutionPolicy>,
    checked_iucs: Option<iuc_batch::Selection>,
    setup_selection: Option<iuc_batch::Selection>,
    batch_queue: Option<iuc_batch::Queue>,
    setup: simulation_setup::Editor,
    rxmer_export: Option<configured_rxmer_export::Completion>,

    // Drop controllers, pending slots and data aliases before this containing charge.
    _fixed_guard: Retained<()>,
}

impl Model {
    /// Admits an idle upstream model's actual layout before final Box allocation.
    /// # Arguments
    /// * `application` - Actual shared host, including its canonical budget.
    /// # Returns
    /// Independent mutable state with a last nonoptional fixed-layout witness.
    /// Inline controller/Pending/Active storage counts once, without scientific copies.
    /// # Errors
    /// Fixed byte admission failure before allocation, readiness or worker changes.
    pub(crate) fn new(application: ApplicationSessions) -> Result<Box<Self>, RetentionError> {
        let fixed_guard = application
            .budget()
            .reserve_resources(RetainedResources {
                payload_bytes: std::mem::size_of::<Self>(),
                ..Default::default()
            })?
            .retain(());
        Ok(Box::new(Self {
            application,
            controller: None,
            pending: None,
            wizard_state: Default::default(),
            preparation_cancelled: false,
            key: None,
            accepted_rxmer: false,
            transmit_iuc: Default::default(),
            report: None,
            last_dispatched_run: None,
            history: None,
            error: WorkerFailure::default(),
            draft: None,
            draft_outcome: drafts::Outcome::default(),
            drop_originals: None,
            drop_inventory: None,
            capture: None,
            designer: None,
            grid: None,
            grid_status: ObservationStatus::default(),
            grid_sequence: 0,
            instrument: None,
            instrument_status: ObservationStatus::default(),
            instrument_sequence: 0,
            project: project::Files::default(),
            execution_plan: None,
            batch_policy: None,
            checked_iucs: None,
            setup_selection: None,
            batch_queue: None,
            setup: Default::default(),
            rxmer_export: None,
            _fixed_guard: fixed_guard,
        }))
    }

    /// Stages a bounded public configuration for background parsing/admission.
    /// # Arguments
    /// * `document` - Exact public configuration or complete measured-plan JSON.
    /// # Returns
    /// Success means preparation started, not that configuration is accepted.
    /// # Errors
    /// Busy, byte policy or spawn rejection preserves accepted configuration/results.
    pub(crate) fn apply(&mut self, document: &[u8]) -> Result<(), String> {
        if self.pending.is_some() || self.is_running() {
            return Err("Stop upstream work before applying a configuration.".into());
        }
        if document.len() > MAX_CONFIGURATION_BYTES {
            return Err("Upstream configuration exceeds the input byte limit.".into());
        }
        let payload_bytes = std::mem::size_of::<Retained<Box<[u8]>>>()
            .checked_add(document.len())
            .ok_or("Upstream configuration ownership size overflowed.")?;
        let reservation = self
            .application
            .budget()
            .reserve_resources(RetainedResources {
                payload_bytes,
                ..Default::default()
            })
            .map_err(|error| format!("{error:?}"))?;
        self.pending = Some(Pending::configuration(
            self.drop_originals.clone(),
            reservation.retain(document.into()),
            self.application.budget().clone(),
            self.application.snapshot(Direction::Upstream).key,
        )?);
        self.preparation_cancelled = false;
        self.error = WorkerFailure::default();
        Ok(())
    }

    /// Requests report-target preparation before actual shared run admission.
    /// # Returns
    /// Unit after staging; Poll reports eventual admission and scientific progress.
    /// # Errors
    /// Global Busy, stale/unconfigured or preparing states preserve previous results.
    #[cfg(test)]
    pub(crate) fn start(&mut self) -> Result<(), String> {
        self.start_job(None)
    }

    fn start_job(&mut self, job: Option<iuc_batch::Job>) -> Result<(), String> {
        if self.pending.is_some() || self.is_running() || self.application.active().is_some() {
            return Err("Another simulation or preparation is active.".into());
        }
        if !self.current() {
            return Err("Apply an upstream configuration before starting.".into());
        }
        let Some(controller) = self.controller.take() else {
            return Err("Apply an upstream configuration before starting.".into());
        };
        match Pending::run(controller, self.application.budget().clone(), job) {
            Ok(pending) => self.pending = Some(pending),
            Err((controller, error)) => {
                self.controller = Some(controller);
                return Err(error);
            }
        }
        self.preparation_cancelled = false;
        self.error = WorkerFailure::default();
        Ok(())
    }

    /// Toggles the same acknowledged upstream run without controlling downstream.
    /// # Returns
    /// Unit after a cooperative request; Poll observes actual acknowledgement.
    /// # Errors
    /// No active owned token or stale controls leave every other direction unchanged.
    pub(crate) fn pause(&self) -> Result<(), String> {
        let controller = self
            .controller
            .as_ref()
            .ok_or("No upstream run is active.")?;
        let (token, progress) = controller.progress().ok_or("No upstream run is active.")?;
        self.application
            .validate_callback(token)
            .map_err(|error| format!("{error:?}"))?;
        if progress.status == RunStatus::Paused {
            controller.resume(token)
        } else {
            controller.pause(token)
        }
        .map_err(|error| format!("{error:?}"))
    }

    /// Requests stop for this exact upstream run, retaining admission until terminal.
    /// # Returns
    /// Unit after suppressing preparation adoption or requesting cooperative stop.
    /// # Errors
    /// Missing/stale ownership cannot cancel another direction or replacement session.
    pub(crate) fn stop(&mut self) -> Result<(), String> {
        self.batch_queue = None;
        // A dispatched atomic Save may already have replaced its destination.
        // Never suppress that successful completion or claim it was cancelled.
        if matches!(self.pending.as_ref(), Some(Pending::ProjectSaved { .. })) {
            return Err("Project Save is finishing. Wait for its completion.".into());
        }
        if matches!(self.pending, Some(Pending::RxmerExport { .. })) {
            self.cancel_rxmer_export();
            return Ok(());
        }
        if self.pending.is_some() {
            self.preparation_cancelled = true;
            return Ok(());
        }
        let (token, _) = self
            .controller
            .as_ref()
            .and_then(UpstreamController::progress)
            .ok_or("No upstream run is active.")?;
        self.application
            .cancel(token)
            .map_err(|error| format!("{error:?}"))
    }

    /// Consumes at most one preparation and one scientific event without waiting.
    /// # Returns
    /// Bounded scalar presentation; no full scientific array crosses to QML.
    pub(crate) fn poll(&mut self) -> serde_json::Value {
        if let Some(prepared) = self.pending.as_ref().and_then(Pending::poll) {
            self.pending = None;
            if let Err(error) = self.adopt_prepared(prepared) {
                self.batch_queue = None;
                self.error = error;
            }
        }
        if let Some(controller) = self.controller.as_ref() {
            if let Some((token, progress)) = controller.progress() {
                match progress.status {
                    RunStatus::Paused => {
                        let _ = self.application.acknowledge_pause(token, true);
                    }
                    RunStatus::Running => {
                        let _ = self.application.acknowledge_pause(token, false);
                    }
                    _ => {}
                }
            }
        }
        let event = self.controller.as_mut().map(UpstreamController::poll);
        match event {
            Some(Ok(ControllerEvent::Report {
                token,
                report,
                history,
            })) => {
                if Some(token) == self.last_dispatched_run
                    && self.application.validate_callback(token).is_ok()
                {
                    self.report = Some((token, report));
                    match history.result {
                        Ok(Some(candidate)) => {
                            if let Err(error) = self.retain_history(candidate) {
                                self.error = self.admit_error(error);
                            }
                        }
                        Ok(None) => {}
                        Err(error) => self.error = error,
                    }
                }
            }
            Some(Ok(ControllerEvent::Terminal(terminal))) => {
                if self.application.validate_callback(terminal.token()).is_ok() {
                    match terminal.status() {
                        WorkerStatus::Completed => {}
                        WorkerStatus::Failed(error) => {
                            self.error = self.admit_error(error.to_string())
                        }
                        WorkerStatus::Panicked => {
                            self.error =
                                WorkerFailure::Static("Upstream worker stopped unexpectedly.")
                        }
                    }
                }
                let completed = matches!(terminal.status(), WorkerStatus::Completed)
                    && self.error.message().is_empty()
                    && self.current()
                    && self.report.as_ref().is_some_and(|(t, r)| {
                        *t == terminal.token() && r.value().status == RunStatus::Completed
                    });
                let finished = self.application.finish(terminal.into_lease()).is_ok();
                if completed && finished {
                    if let Err(error) = self.next_checked() {
                        self.error = self.admit_error(error);
                    }
                } else {
                    self.batch_queue = None;
                }
            }
            Some(Err(error)) => self.error = self.admit_error(format!("{error:?}")),
            _ => {}
        }
        self.state()
    }

    fn adopt_prepared(&mut self, prepared: Prepared) -> Result<(), WorkerFailure> {
        match prepared {
            Prepared::RxmerExport {
                controller,
                candidate,
                delivery: _delivery_guard,
            } => {
                self.controller = Some(controller);
                self.rxmer_export = Some(candidate);
            }
            Prepared::Execution {
                purpose,
                expected,
                controller,
                candidate,
                delivery: _delivery_guard,
            } => {
                self.controller = Some(controller);
                let candidate = *candidate;
                if purpose.is_setup() {
                    self.finish_simulation_setup(expected, purpose, candidate);
                    return Ok(());
                }
                if self.preparation_cancelled {
                    return Err(WorkerFailure::Static(
                        "Execution planning was cancelled. The previous policy is still active.",
                    ));
                }
                self.adopt_execution(expected, candidate?, purpose)?;
            }
            Prepared::ProjectSaved {
                expected,
                candidate,
                delivery: _delivery_guard,
            } => {
                self.adopt_project_save(expected, candidate)?;
            }
            Prepared::ProjectOpened {
                expected,
                permission,
                candidate,
                delivery: _delivery_guard,
            } => {
                self.adopt_project_open(expected, permission, candidate)?;
            }
            Prepared::Instrument {
                delivery: _delivery_guard,
                expected,
                run,
                controller,
                candidate,
            } => {
                self.controller = Some(controller);
                if self.preparation_cancelled {
                    self.instrument_status = ObservationStatus::Cancelled;
                    return Ok(());
                }
                if self.application.snapshot(Direction::Upstream).key != expected
                    || self.report.as_ref().map(|(token, _)| *token) != run
                {
                    self.instrument_status = ObservationStatus::Rejected;
                    return Err(WorkerFailure::Static(
                        "Upstream observation context changed during preparation.",
                    ));
                }
                match candidate {
                    Ok(display) => {
                        self.instrument = Some(instrument_view::Observation {
                            key: expected,
                            run,
                            display,
                        });
                        self.instrument_status = ObservationStatus::Ready;
                        self.error = Default::default();
                    }
                    Err(error) => {
                        self.instrument_status = ObservationStatus::Rejected;
                        return Err(error);
                    }
                }
            }
            Prepared::Grid {
                delivery: _delivery_guard,
                expected,
                controller,
                candidate,
            } => {
                self.controller = Some(controller);
                if self.preparation_cancelled {
                    self.grid_status = ObservationStatus::Cancelled;
                    return Ok(());
                }
                if self.application.snapshot(Direction::Upstream).key != expected {
                    self.grid_status = ObservationStatus::Rejected;
                    return Err(WorkerFailure::Static(
                        "Upstream configuration changed during resource observation.",
                    ));
                }
                match candidate {
                    Ok(display) => {
                        self.grid = Some((expected, display));
                        self.grid_status = ObservationStatus::Ready;
                        self.error = Default::default();
                    }
                    Err(error) => {
                        self.grid_status = ObservationStatus::Rejected;
                        return Err(error);
                    }
                }
            }
            Prepared::Capture {
                delivery: _delivery_guard,
                expected,
                candidate,
                designer,
            } => {
                if self.preparation_cancelled {
                    return Ok(());
                }
                if self.application.snapshot(Direction::Upstream).key != expected {
                    return Err(WorkerFailure::Static(
                        "Upstream configuration changed during capture inspection.",
                    ));
                }
                if designer {
                    self.designer = Some(candidate?);
                } else {
                    self.capture = Some(candidate?);
                }
            }
            Prepared::Edit {
                intent,
                delivery: _delivery_guard,
                controller,
                draft,
                candidate,
            } => {
                // Restore the unchanged old owner before handling every terminal path.
                self.controller = Some(controller);
                if !self
                    .draft
                    .as_ref()
                    .is_some_and(|current| std::sync::Arc::ptr_eq(current, &draft))
                {
                    return Ok(());
                }
                if self.preparation_cancelled {
                    self.draft_outcome = drafts::Outcome::Cancelled;
                    return Ok(());
                }
                if self.application.snapshot(Direction::Upstream).key != draft.value().base {
                    self.draft_outcome = drafts::Outcome::Stale;
                    return Err(WorkerFailure::Static(
                        "Upstream configuration changed during draft preparation.",
                    ));
                }
                let candidate = match candidate {
                    Ok(candidate) => candidate,
                    Err(error) => {
                        self.draft_outcome = drafts::Outcome::Rejected;
                        return Err(error);
                    }
                };
                if intent == drafts::EditIntent::Preview {
                    self.draft_outcome = drafts::Outcome::Previewed;
                    return Ok(());
                }
                let key = match self
                    .application
                    .configure_idle_upstream_if(draft.value().base, true)
                {
                    Ok(key) => key,
                    Err(error) => {
                        self.draft_outcome = drafts::Outcome::Rejected;
                        return Err(self.admit_error(format!("{error:?}")));
                    }
                };
                // This key is issued by the upstream host; the sole constructor
                // error is a downstream direction, which cannot occur here.
                self.install_edited_session(key, candidate);
                self.draft_outcome = drafts::Outcome::Accepted;
            }
            Prepared::Configuration {
                delivery: _delivery_guard,
                expected,
                candidate,
            } => {
                if self.preparation_cancelled {
                    return Ok(());
                }
                if self.application.snapshot(Direction::Upstream).key != expected {
                    return Err(WorkerFailure::Static(
                        "Upstream configuration changed during preparation.",
                    ));
                }
                let candidate = candidate?;
                let key = self
                    .application
                    .configure_upstream(true)
                    .map_err(|error| self.admit_error(format!("{error:?}")))?;
                self.install_edited_session(key, candidate);
                if self.draft.is_some() {
                    self.draft_outcome = drafts::Outcome::Stale;
                }
            }
            Prepared::Run {
                delivery: _delivery_guard,
                controller,
                target,
            } => {
                self.controller = Some(controller);
                if self.preparation_cancelled {
                    return Ok(());
                }
                self.dispatch(target?)
                    .map_err(|error| self.admit_error(error))?;
            }
        }
        Ok(())
    }

    fn dispatch(&mut self, target: PreparedRun) -> Result<(), String> {
        let key = self.key.ok_or("Upstream configuration changed.")?;
        let control = UpstreamControl::new(RunControl::new(), self.application.budget())
            .map_err(|error| format!("{error:?}"))?;
        let lease = self
            .application
            .begin(key, control.clone())
            .map_err(|error| format!("{error:?}"))?;
        let controller = self
            .controller
            .as_mut()
            .expect("Prepared run restores its accepted owner");
        let token = lease.token();
        if let Err(error) = controller.start(lease, control, target, RUN_COMPLETION_CAPACITY) {
            let (reason, lease) = error.into_parts();
            let _ = self.application.finish(lease);
            return Err(format!("{reason:?}"));
        }
        self.last_dispatched_run = Some(token);
        Ok(())
    }

    fn admit_error(&self, message: String) -> WorkerFailure {
        WorkerFailure::admit_with_fallback(
            error_text(message).into(),
            self.application.budget(),
            WORKER_FAILURE_ADMISSION_MESSAGE,
        )
    }

    /// Publishes the admitted project's identity and block readiness together.
    /// # Arguments
    /// * `key` - New upstream identity from the successful application transaction.
    /// * `session` - Prepared scientific owner, or None for a blank project.
    fn install_edited_session(&mut self, key: SessionKey, mut candidate: PreparedSession) {
        if let Some(current) = self.controller.as_ref() {
            candidate.spectrum_analyzer = current.spectrum_analyzer;
            if candidate.iuc_run_selection.is_none() {
                candidate.iuc_run_selection = current.iuc_run_selection.filter(|saved| {
                    let selection = iuc_batch::Selection {
                        mask: saved.checked_mask,
                        scope: saved.payload_scope,
                    };
                    selection.mask & !candidate.transmit_iuc.available_mask() == 0
                        && candidate.transmit_iuc.selected.is_some_and(|iuc| {
                            selection.mask & (1 << iuc) != 0
                                && selection.policy(iuc, saved.policy).ok()
                                    == candidate.transmit_iuc.policy
                        })
                });
            }
        }
        self.install_session(key, Some(candidate));
        self.report = None;
        self.grid = None;
        self.instrument = None;
        self.instrument_status = ObservationStatus::Unavailable;
        self.grid_status = ObservationStatus::Unavailable;
        self.error = WorkerFailure::default();
    }

    fn install_session(&mut self, key: SessionKey, session: Option<PreparedSession>) {
        let saved = session.as_ref().and_then(|s| s.iuc_run_selection);
        self.batch_policy = saved.map(|s| s.policy);
        self.checked_iucs = saved.map(|s| iuc_batch::Selection {
            mask: s.checked_mask,
            scope: s.payload_scope,
        });
        self.batch_queue = None;
        self.wizard_state = Default::default();
        self.setup = Default::default();
        self.rxmer_export = None;
        self.transmit_iuc = session
            .as_ref()
            .map(|prepared| prepared.transmit_iuc)
            .unwrap_or_default();
        self.accepted_rxmer = session.as_ref().is_some_and(|prepared| prepared.uses_rxmer);
        self.key = session.as_ref().map(|_| key);
        self.controller = session.map(|prepared| {
            UpstreamController::new(key, prepared)
                .expect("Upstream transaction supplies an upstream key")
        });
    }

    fn current(&self) -> bool {
        self.key
            .is_some_and(|key| self.application.snapshot(Direction::Upstream).key == key)
    }

    fn is_running(&self) -> bool {
        self.controller
            .as_ref()
            .and_then(UpstreamController::progress)
            .is_some()
    }
}

/// Preserves the existing Qt diagnostic character limit for every upstream path.
///
/// # Arguments
/// * `error` - Temporary rendered text from the original application/public error.
///
/// # Returns
/// The unchanged bounded prefix. Retained worker text is separately admitted before
/// enqueue; independent GUI copies use the same admitted error owner.
pub(super) fn error_text(error: impl AsRef<str>) -> String {
    crate::shared::worker_failure::bounded_message(error)
}

/// Render Basic source coordinates before the potentially long original cause.
/// # Arguments
/// * `error` - Structured validation failure returned by the public upstream API.
/// # Returns
/// A message within the same UI limit used by every upstream worker.
fn basic_diagnostic(error: merlin::upstream::BasicOfdmaError) -> String {
    use std::fmt::Write;
    let mut message = format!("{:?}: {}", error.category, error.field);
    if let Some(iuc) = error.iuc {
        let _ = write!(message, " · IUC {iuc}");
    }
    if let Some([low, high]) = error.interval {
        let _ = write!(message, " · [{low}, {high}) Hz");
    }
    let _ = write!(message, " at {}", error.pointer);
    if let Some(cause) = error.cause {
        let _ = write!(message, " ({cause})");
    }
    error_text(message)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod fixed_retention_tests;

#[cfg(test)]
mod measured_tests;
