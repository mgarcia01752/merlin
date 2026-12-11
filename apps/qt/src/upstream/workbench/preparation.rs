/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Finite off-GUI preparation; these threads never hold a simulation run lease.
mod capture;
mod edit;
mod grid;
mod instrument;
mod project;
pub(super) mod query;
use super::captures::CaptureDisplay;
use super::drafts::SharedDraft;
use super::grid::Display as GridDisplay;
use super::{error_text, UpstreamController};
use crate::upstream::{PreparedRun, PreparedSession};
use crate::{
    shared::{
        presentation::constants::WORKER_FAILURE_ADMISSION_MESSAGE, worker_failure::WorkerFailure,
    },
    shell::{
        admit_task, bounded_channel, run_task, AdmittedTask, DeliveryReceiver, Retained,
        RetainedResources, RetentionBudget, RetentionReservation, SessionKey,
    },
};
use merlin::upstream::{inputs::MeasuredExperiment, ConfigurationDocument};
use serde::Deserialize;
use std::sync::{mpsc::TryRecvError, Arc, Mutex};

// One preparation per model and one completion; unrelated to scientific callbacks.
pub(super) const PREPARATION_COMPLETION_CAPACITY: usize = 1;

// One additional Arc pointee while the controller lives outside its GUI model.
const CONTROLLER_SLOT_SHARED_ROOTS: usize = 1;

// Content routing selects a public parser; that parser remains authoritative.
const MEASURED_INPUT_FORMAT: &str = "merlin.upstream.measured-experiment";
const DERIVED_MEASURED_INPUT_FORMAT: &str = "merlin.upstream.derived-measured-experiment";

/// Extracts the source format and application markers before loading.
#[derive(Deserialize)]
struct InputFormat {
    format: Option<String>,
    application: Option<String>,
}

/// Shares upstream controller ownership while a worker prepares a result.
type ControllerSlot = Arc<Retained<Mutex<Option<UpstreamController>>>>;

/// Tracks an in-flight upstream preparation and its delivery handles.
pub(super) enum Pending {
    RxmerExport {
        owner: ControllerSlot,
        cancel: Arc<Retained<std::sync::atomic::AtomicBool>>,
        receiver: DeliveryReceiver<super::configured_rxmer_export::Completion>,
    },
    ProjectSaved {
        expected: crate::shell::ProjectSnapshot,
        receiver: DeliveryReceiver<Result<Retained<super::project::Written>, WorkerFailure>>,
    },
    ProjectOpened {
        expected: crate::shell::ProjectSnapshot,
        permission: crate::shell::ReplacePermission,
        receiver: DeliveryReceiver<Result<Retained<super::project::Opened>, WorkerFailure>>,
    },
    Instrument {
        expected: SessionKey,
        run: Option<crate::shell::RunToken>,
        receiver: DeliveryReceiver<Result<Retained<super::instruments::Display>, WorkerFailure>>,
        owner: ControllerSlot,
    },
    Execution {
        purpose: super::simulation_setup::Purpose,
        expected: SessionKey,
        receiver:
            DeliveryReceiver<Result<Retained<super::execution_control::Candidate>, WorkerFailure>>,
        owner: ControllerSlot,
    },
    Grid {
        expected: SessionKey,
        receiver: DeliveryReceiver<Result<Retained<GridDisplay>, WorkerFailure>>,
        owner: ControllerSlot,
    },
    Capture {
        expected: SessionKey,
        designer: bool,
        receiver: DeliveryReceiver<Result<Retained<CaptureDisplay>, WorkerFailure>>,
    },
    Edit {
        intent: super::drafts::EditIntent,
        draft: SharedDraft,
        receiver: DeliveryReceiver<Result<PreparedSession, WorkerFailure>>,
        owner: ControllerSlot,
    },
    Configuration {
        expected: SessionKey,
        receiver: DeliveryReceiver<Result<PreparedSession, WorkerFailure>>,
    },
    Run {
        receiver: DeliveryReceiver<Result<PreparedRun, WorkerFailure>>,
        owner: ControllerSlot,
    },
}

/// Identifies a finished preparation awaiting installation or delivery.
pub(super) enum Prepared {
    RxmerExport {
        controller: UpstreamController,
        candidate: super::configured_rxmer_export::Completion,
        delivery: Option<RetentionReservation>,
    },
    ProjectSaved {
        expected: crate::shell::ProjectSnapshot,
        candidate: Result<Retained<super::project::Written>, WorkerFailure>,
        delivery: Option<RetentionReservation>,
    },
    ProjectOpened {
        expected: crate::shell::ProjectSnapshot,
        permission: crate::shell::ReplacePermission,
        candidate: Result<Retained<super::project::Opened>, WorkerFailure>,
        delivery: Option<RetentionReservation>,
    },
    Instrument {
        expected: SessionKey,
        run: Option<crate::shell::RunToken>,
        controller: UpstreamController,
        candidate: Result<Retained<super::instruments::Display>, WorkerFailure>,
        delivery: Option<RetentionReservation>,
    },
    Execution {
        purpose: super::simulation_setup::Purpose,
        expected: SessionKey,
        controller: UpstreamController,
        candidate: Box<Result<Retained<super::execution_control::Candidate>, WorkerFailure>>,
        delivery: Option<RetentionReservation>,
    },
    Grid {
        expected: SessionKey,
        controller: UpstreamController,
        candidate: Result<Retained<GridDisplay>, WorkerFailure>,
        delivery: Option<RetentionReservation>,
    },
    Capture {
        expected: SessionKey,
        designer: bool,
        candidate: Result<Retained<CaptureDisplay>, WorkerFailure>,
        delivery: Option<RetentionReservation>,
    },
    Edit {
        intent: super::drafts::EditIntent,
        draft: SharedDraft,
        controller: UpstreamController,
        candidate: Result<PreparedSession, WorkerFailure>,
        delivery: Option<RetentionReservation>,
    },
    Configuration {
        expected: SessionKey,
        candidate: Result<PreparedSession, WorkerFailure>,
        delivery: Option<RetentionReservation>,
    },
    Run {
        controller: UpstreamController,
        target: Result<PreparedRun, WorkerFailure>,
        delivery: Option<RetentionReservation>,
    },
}

impl Pending {
    /// Parses and admits a candidate away from the Qt thread.
    /// # Arguments
    /// * `bytes` - Bounded original public configuration document.
    /// * `budget` - Same application retention policy as accepted owners.
    /// * `expected` - Canonical key captured before preparation; checked at adoption.
    /// # Returns
    /// One pending completion; discarded receivers cannot adopt into any model.
    /// # Errors
    /// Thread creation failure leaves accepted configuration untouched.
    pub(super) fn configuration(
        originals: Option<crate::downstream::workbench::project_load::combined::Document>,
        bytes: Retained<Box<[u8]>>,
        budget: RetentionBudget,
        expected: SessionKey,
    ) -> Result<Self, String> {
        let (sender, receiver) = bounded_channel(&budget, PREPARATION_COMPLETION_CAPACITY)
            .map_err(|error| error_text(format!("{error:?}")))?;
        let delivery = sender
            .reserve()
            .map_err(|error| error_text(format!("{error:?}")))?;
        let bytes = Box::new(bytes);
        let task_budget = budget.clone();
        let task = admit_task(&task_budget, move || {
            let prepared = prepare_input(bytes.value(), &budget)
                .and_then(|candidate| {
                    super::drop_inputs::validate_edit(candidate, originals.as_ref())
                })
                .map_err(error_text)
                .map_err(|message| {
                    WorkerFailure::admit_with_fallback(
                        message.into(),
                        &budget,
                        WORKER_FAILURE_ADMISSION_MESSAGE,
                    )
                });
            let _ = delivery.send(prepared);
        })
        .map_err(|error| error_text(format!("{error:?}")))?;
        std::thread::Builder::new()
            .name("merlin-upstream-prepare".into())
            .spawn(move || run_task(task))
            .map_err(|error| error_text(error.to_string()))?;
        Ok(Self::Configuration { expected, receiver })
    }

    /// Preflights the actual report target while preserving the idle controller.
    /// # Arguments
    /// * `controller` - Accepted idle owner; never cloned or scientifically run here.
    /// * `budget` - Canonical counter for the prepared target and queued failure.
    /// # Returns
    /// Pending result retaining the original owner even if preflight unwinds.
    /// # Errors
    /// Slot admission or spawn failure returns the original controller unchanged.
    /// Fixed slot storage is reserved before Arc/channel/spawn; worker aliases
    /// retain it through cancellation, disconnect or GUI-owner destruction.
    #[expect(
        clippy::result_large_err,
        reason = "Admission failure must return the original controller without a new heap allocation."
    )]
    pub(super) fn run(
        controller: UpstreamController,
        budget: RetentionBudget,
        job: Option<super::iuc_batch::Job>,
    ) -> Result<Self, (UpstreamController, String)> {
        Self::run_with(controller, budget, job, |task| {
            std::thread::Builder::new()
                .name("merlin-upstream-target".into())
                .spawn(move || run_task(task))
                .map(drop)
        })
    }

    /// Dispatches the same admitted task through the selected OS starter.
    ///
    /// # Arguments
    /// * `controller`, `budget` - Original accepted owner and canonical counter.
    /// * `start` - Called only after actual slot, transport and closure admission.
    ///
    /// # Returns
    /// The ordinary pending target operation without changing its scientific call.
    ///
    /// # Errors
    /// Admission or OS dispatch rejection returns the original idle controller.
    #[expect(
        clippy::result_large_err,
        reason = "Admission failure must return the original controller without a new heap allocation."
    )]
    pub(super) fn run_with(
        controller: UpstreamController,
        budget: RetentionBudget,
        job: Option<super::iuc_batch::Job>,
        start: impl FnOnce(AdmittedTask) -> std::io::Result<()>,
    ) -> Result<Self, (UpstreamController, String)> {
        let reservation = match budget.reserve_resources(RetainedResources {
            payload_bytes: std::mem::size_of::<Retained<Mutex<Option<UpstreamController>>>>(),
            ordered_entries: 0,
            shared_roots: CONTROLLER_SLOT_SHARED_ROOTS,
            ..RetainedResources::default()
        }) {
            Ok(reservation) => reservation,
            Err(error) => return Err((controller, error_text(format!("{error:?}")))),
        };
        let owner = Arc::new(reservation.retain(Mutex::new(Some(controller))));
        let worker_owner = Arc::clone(&owner);
        let transport = (|| {
            let (sender, receiver) = bounded_channel(&budget, PREPARATION_COMPLETION_CAPACITY)?;
            let delivery = sender.reserve()?;
            let task_budget = budget.clone();
            let task = admit_task(&task_budget, move || {
                let target = {
                    let slot = worker_owner
                        .value()
                        .lock()
                        .unwrap_or_else(|error| error.into_inner());
                    let controller = slot
                        .as_ref()
                        .expect("Preparation owns its accepted controller");
                    match job {
                        Some(job) => job.prepare(controller, &budget),
                        None => controller
                            .prepare_run()
                            .map_err(|error| error_text(format!("{error:?}"))),
                    }
                    .map_err(|message| {
                        WorkerFailure::admit_with_fallback(
                            message.into(),
                            &budget,
                            WORKER_FAILURE_ADMISSION_MESSAGE,
                        )
                    })
                };
                let _ = delivery.send(target);
            })?;
            Ok::<_, crate::shell::RetentionError>((receiver, task))
        })();
        let (receiver, task) = match transport {
            Ok(prepared) => prepared,
            Err(error) => return Err((take_controller(&owner), error_text(format!("{error:?}")))),
        };
        let spawned = start(task);
        if let Err(error) = spawned {
            let controller = take_controller(&owner);
            return Err((controller, error_text(error.to_string())));
        }
        Ok(Self::Run { receiver, owner })
    }

    /// Polls at most one completion without waiting for unfinished preparation.
    /// # Returns
    /// None while pending; original owner and an explicit error after disconnection.
    pub(super) fn poll(&self) -> Option<Prepared> {
        match self {
            Self::RxmerExport {
                owner, receiver, ..
            } => receive(receiver).map(|(delivery, candidate)| Prepared::RxmerExport {
                controller: take_controller(owner),
                candidate,
                delivery,
            }),
            Self::ProjectSaved { expected, receiver } => {
                receive(receiver).map(|(delivery, candidate)| Prepared::ProjectSaved {
                    expected: *expected,
                    candidate,
                    delivery,
                })
            }
            Self::ProjectOpened {
                expected,
                permission,
                receiver,
            } => receive(receiver).map(|(delivery, candidate)| Prepared::ProjectOpened {
                expected: *expected,
                permission: *permission,
                candidate,
                delivery,
            }),
            Self::Instrument {
                expected,
                run,
                receiver,
                owner,
            } => receive(receiver).map(|(delivery, candidate)| Prepared::Instrument {
                expected: *expected,
                run: *run,
                controller: take_controller(owner),
                candidate,
                delivery,
            }),
            Self::Execution {
                purpose,
                expected,
                receiver,
                owner,
            } => receive(receiver).map(|(delivery, candidate)| Prepared::Execution {
                purpose: *purpose,
                expected: *expected,
                controller: take_controller(owner),
                candidate: Box::new(candidate),
                delivery,
            }),
            Self::Grid {
                expected,
                receiver,
                owner,
            } => receive(receiver).map(|(delivery, candidate)| Prepared::Grid {
                expected: *expected,
                controller: take_controller(owner),
                candidate,
                delivery,
            }),
            Self::Capture {
                expected,
                receiver,
                designer,
            } => receive(receiver).map(|(delivery, candidate)| Prepared::Capture {
                expected: *expected,
                delivery,
                candidate,
                designer: *designer,
            }),
            Self::Edit {
                intent,
                draft,
                receiver,
                owner,
            } => receive(receiver).map(|(delivery, candidate)| Prepared::Edit {
                intent: *intent,
                draft: Arc::clone(draft),
                controller: take_controller(owner),
                candidate,
                delivery,
            }),
            Self::Configuration { expected, receiver } => {
                receive(receiver).map(|(delivery, candidate)| Prepared::Configuration {
                    expected: *expected,
                    delivery,
                    candidate,
                })
            }
            Self::Run { receiver, owner } => {
                receive(receiver).map(|(delivery, target)| Prepared::Run {
                    controller: take_controller(owner),
                    delivery,
                    target,
                })
            }
        }
    }
}

fn prepare_input(bytes: &[u8], budget: &RetentionBudget) -> Result<PreparedSession, String> {
    let identity = serde_json::from_slice::<InputFormat>(bytes).ok();
    if identity
        .as_ref()
        .and_then(|header| header.application.as_deref())
        == Some("MERLIN")
    {
        return Err("This is a saved MERLIN workbench. Use File → Open to restore it.".into());
    }
    let format = identity
        .as_ref()
        .and_then(|header| header.format.as_deref());
    if format == Some(merlin::upstream::BASIC_OFDMA_FORMAT) {
        let basic = merlin::upstream::BasicOfdmaConfiguration::from_json(bytes)
            .map_err(crate::upstream::workbench::basic_diagnostic)?;
        PreparedSession::from_basic(basic, budget).map_err(|error| format!("{error:?}"))
    } else if matches!(
        format,
        Some(MEASURED_INPUT_FORMAT | DERIVED_MEASURED_INPUT_FORMAT)
    ) {
        let plan = MeasuredExperiment::from_json(bytes).map_err(|error| error.to_string())?;
        PreparedSession::from_measured(plan, super::observation_policy::instruments()?, budget)
            .map_err(|error| format!("{error:?}"))
    } else {
        let document =
            ConfigurationDocument::from_json(bytes).map_err(|error| error.to_string())?;
        PreparedSession::from_document(document, super::observation_policy::instruments()?, budget)
            .map_err(|error| format!("{error:?}"))
    }
}

fn receive<T>(
    receiver: &DeliveryReceiver<Result<T, WorkerFailure>>,
) -> Option<(Option<RetentionReservation>, Result<T, WorkerFailure>)> {
    match receiver.try_recv() {
        Ok(value) => {
            let (value, guard) = value.into_parts();
            Some((Some(guard), value))
        }
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some((
            None,
            Err(WorkerFailure::Static(
                "Upstream preparation stopped unexpectedly.",
            )),
        )),
    }
}

fn take_controller(owner: &ControllerSlot) -> UpstreamController {
    owner
        .value()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .take()
        .expect("A preparation completion is consumed exactly once")
}

#[cfg(test)]
mod transport_retention_tests;
