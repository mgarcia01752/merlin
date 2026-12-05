/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Direction-scoped asynchronous preview and atomic installation of execution policy.
use super::{
    application_error, latest, lifecycle::owner_error, metadata, request_retention, Model,
    SharedPlan, SharedRequest,
};
use crate::{
    shared::{
        presentation::{
            constants::WORKER_FAILURE_ADMISSION_MESSAGE,
            execution::{display, parse_entry, plan_display},
        },
        worker_failure::WorkerFailure,
    },
    shell::{
        admit_task, bounded_channel, run_task, DeliveryReceiver, Direction, Retained,
        RetainedResources, RetentionBudget, SessionKey,
    },
};
use merlin::common::{ExecutionPlan, ExecutionPolicy};
use serde_json::{json, Value};
use std::{
    mem::size_of,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    time::{Duration, Instant},
};

/// A GUI preview has its own host-work budget independent of modeled airtime.
const PREVIEW_TIMEOUT: Duration = Duration::from_secs(20);
// Each preview emits exactly one terminal validation result. Cancellation is
// shared between the foreground editor and its single passive worker.
const PREVIEW_REPLY_SLOTS: usize = 1;
const CANCELLATION_ROOTS: usize = 1;
/// Owns the bounded execution plans indexed by downstream profile ID.
type Rows = Retained<Vec<(u8, ExecutionPlan)>>;
/// Couples candidate plan rows to their prepared request and sweep plan.
struct Candidate {
    rows: Rows,
    request: SharedRequest,
    plan: SharedPlan,
}
/// Delivers a prepared execution candidate or its worker failure.
type Reply = Result<Candidate, WorkerFailure>;
/// Tracks an asynchronous plan request and the session authorized to accept it.
struct Pending {
    key: SessionKey,
    apply: bool,
    setup: bool,
    policy: ExecutionPolicy,
    cancel: Arc<Retained<AtomicBool>>,
    receiver: DeliveryReceiver<Reply>,
}

/// Keeps the pending plan, applied rows and draft preview for Simulation Control.
#[derive(Default)]
pub(super) struct Editor {
    pending: Option<Pending>,
    rows: Option<Rows>,
    draft_rows: Option<Rows>,
    setup_applied: bool,
    error: WorkerFailure,
}
impl Editor {
    /// Returns whether this GUI model still owns an asynchronous preview.
    /// # Returns
    /// True until the terminal delivery is acknowledged or the model is dropped.
    pub(super) fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Checks retained receipt and diagnostic ownership before model transfer.
    /// # Arguments
    /// * `budget` - Destination application's canonical host owner.
    /// # Returns
    /// True for an empty editor or matching admitted rows and error.
    pub(super) fn owns(&self, budget: &RetentionBudget) -> bool {
        self.rows.as_ref().is_none_or(|rows| budget.owns(rows))
            && self
                .draft_rows
                .as_ref()
                .is_none_or(|rows| budget.owns(rows))
            && self.error.owns(budget)
    }

    /// Invalidates cached receipts and cancels the current preview.
    /// # Returns
    /// The worker stays tracked until foreground polling acknowledges its terminal state.
    pub(super) fn invalidate(&mut self) {
        if let Some(worker) = &self.pending {
            worker.cancel.value().store(true, Ordering::Release);
        }
        self.setup_applied = false;
        self.draft_rows = None;
        self.rows = None;
        self.error = WorkerFailure::default();
    }
}
impl Drop for Editor {
    fn drop(&mut self) {
        self.invalidate();
    }
}

fn prepare(
    original: &SharedPlan,
    policy: ExecutionPolicy,
    budget: &RetentionBudget,
    cancel: &AtomicBool,
) -> Result<Candidate, String> {
    let started = Instant::now();
    let stop = || cancel.load(Ordering::Acquire) || started.elapsed() >= PREVIEW_TIMEOUT;
    let candidate = original
        .value()
        .with_execution_policy_until(policy, &stop)
        .map_err(|error| error.to_string())?;
    let ids = candidate.info().selected_profile_ids;
    let mut rows = Vec::with_capacity(ids.len());
    let first = candidate
        .request_until(0, &stop)
        .map_err(|error| error.to_string())?;
    for (index, id) in ids.iter().enumerate() {
        let request = if index == 0 {
            first.clone()
        } else {
            candidate
                .request_until(index, &stop)
                .map_err(|error| error.to_string())?
        };
        let receipt = request
            .execution_plan_until(&stop)
            .map_err(|error| error.to_string())?;
        rows.push((id.value(), receipt));
    }
    let rows = budget
        .reserve_resources(RetainedResources {
            payload_bytes: size_of::<Vec<(u8, ExecutionPlan)>>()
                + rows.capacity() * size_of::<(u8, ExecutionPlan)>(),
            ordered_entries: rows.len(),
            ..Default::default()
        })
        .map_err(|error| format!("Execution plan rows: {error:?}"))?
        .retain(rows);
    let request = request_retention::admit_request(first, budget).map_err(owner_error)?;
    let plan = request_retention::admit_plan(candidate, budget).map_err(owner_error)?;
    Ok(Candidate {
        rows,
        request,
        plan,
    })
}

impl Model {
    /// Previews a policy against all accepted profiles and optionally submits it.
    /// # Arguments
    /// * `entry` - Bounded unit entry or canonical JSON; empty inspects the current policy.
    /// * `apply` - Install the candidate only when its original generation remains current.
    /// # Returns
    /// Pending or a synchronous bounded input/admission error; never starts a run.
    pub(crate) fn execution_control(&mut self, entry: &str, apply: bool) -> Value {
        self.plan_execution(entry, apply, false)
    }

    /// Plan the Setup draft for each selected profile, or apply the accepted request.
    /// Preview receipts are separate from the accepted Plan / Progress rows.
    ///
    /// # Arguments
    /// * `entry` - Serialized allocation or payload policy from the editor.
    /// * `apply` - Commit the policy when planning succeeds for the same session generation.
    ///
    /// # Returns
    /// The pending state of the planning worker or a bounded validation error.
    pub(crate) fn execution_setup(&mut self, entry: &str, apply: bool) -> Value {
        self.plan_execution(entry, apply, true)
    }

    /// Discard the Setup draft and prevent a queued completion from changing the accepted project.
    /// A subsequent poll releases any outstanding worker after it observes cancellation.
    pub(crate) fn cancel_execution_setup(&mut self) {
        if let Some(worker) = self
            .execution
            .pending
            .as_ref()
            .filter(|worker| worker.setup)
        {
            worker.cancel.value().store(true, Ordering::Release);
        }
        self.execution.setup_applied = false;
        self.execution.draft_rows = None;
    }

    fn plan_execution(&mut self, entry: &str, apply: bool, setup: bool) -> Value {
        self.poll_execution();
        let submit = || -> Result<Pending, String> {
            if self.execution.pending.is_some() {
                return Err("A downstream plan is still pending.".into());
            }
            if self.context.application.active().is_some() {
                return Err("Stop the active simulation before changing execution policy.".into());
            }
            let key = self
                .generation
                .ok_or("Configure the downstream receiver first.")?;
            if key != self.context.application.snapshot(Direction::Downstream).key {
                return Err("Downstream configuration changed. Reopen Simulation Control.".into());
            }
            let options = self
                .options
                .as_ref()
                .ok_or("Configure the downstream receiver first.")?;
            let policy = if entry.is_empty() {
                options.execution_policy
            } else {
                parse_entry(entry)?
            };
            let budget = self.context.application.budget().clone();
            // The same application's admitted allocation remains charged until the
            // last alias drops, even if the user reconfigures the accepted model.
            let original = Arc::clone(
                self.plan
                    .as_ref()
                    .ok_or("Admit downstream inputs and a profile before planning.")?,
            );
            let receipt_error = |error| format!("Execution preview transport: {error:?}");
            let reservation = budget
                .reserve_resources(RetainedResources {
                    payload_bytes: size_of::<Retained<AtomicBool>>(),
                    shared_roots: CANCELLATION_ROOTS,
                    ..Default::default()
                })
                .map_err(receipt_error)?;
            let cancel = Arc::new(reservation.retain(AtomicBool::new(false)));
            let flag = Arc::clone(&cancel);
            let (sender, receiver) =
                bounded_channel(&budget, PREVIEW_REPLY_SLOTS).map_err(receipt_error)?;
            let delivery = sender.reserve().map_err(receipt_error)?;
            let task_budget = budget.clone();
            let task = admit_task(&task_budget, move || {
                let result = prepare(&original, policy, &budget, flag.value()).map_err(|message| {
                    WorkerFailure::admit_with_fallback(
                        message.into(),
                        &budget,
                        WORKER_FAILURE_ADMISSION_MESSAGE,
                    )
                });
                let _ = delivery.send(result);
            })
            .map_err(receipt_error)?;
            std::thread::Builder::new()
                .name("downstream-execution-plan".into())
                .spawn(move || run_task(task))
                .map_err(|error| format!("Cannot start execution preview: {error}"))?;
            Ok(Pending {
                key,
                apply,
                setup,
                policy,
                cancel,
                receiver,
            })
        };
        match submit() {
            Ok(pending) => {
                if setup {
                    self.execution.setup_applied = false;
                }
                self.execution.error = WorkerFailure::default();
                self.execution.pending = Some(pending);
                self.execution_state()
            }
            Err(error) => {
                let mut state = self.execution_state();
                state["error"] = error.into();
                state
            }
        }
    }

    /// Polls and commits a completed matching plan without waiting for the worker.
    pub(crate) fn execution_status(&mut self) -> Value {
        self.poll_execution();
        self.execution_state()
    }

    fn poll_execution(&mut self) {
        let Some(pending) = &self.execution.pending else {
            return;
        };
        let (received, _delivery_guard) = match pending.receiver.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => (
                Err(WorkerFailure::Static(
                    "Downstream preview worker disconnected.",
                )),
                None,
            ),
            Ok(frame) => {
                let (result, guard) = frame.into_parts();
                (result, Some(guard))
            }
        };
        let pending = self
            .execution
            .pending
            .take()
            .expect("polled current worker");
        let current = self.context.application.snapshot(Direction::Downstream).key;
        if pending.cancel.value().load(Ordering::Acquire)
            || current != pending.key
            || self.generation != Some(current)
        {
            return;
        }
        match received {
            Ok(candidate) => {
                let Candidate {
                    rows,
                    plan,
                    request,
                } = candidate;
                if pending.apply {
                    if let Err(error) =
                        self.install_execution(current, pending.policy, plan, request)
                    {
                        self.execution.error = WorkerFailure::admit_with_fallback(
                            error.into(),
                            self.context.application.budget(),
                            WORKER_FAILURE_ADMISSION_MESSAGE,
                        );
                        return;
                    }
                }
                self.execution.setup_applied = pending.setup && pending.apply;
                if pending.setup && !pending.apply {
                    self.execution.draft_rows = Some(rows);
                } else {
                    self.execution.rows = Some(rows);
                }
                self.execution.error = WorkerFailure::default();
            }
            Err(error) => self.execution.error = error,
        }
    }

    fn install_execution(
        &mut self,
        expected: SessionKey,
        policy: ExecutionPolicy,
        plan: SharedPlan,
        request: SharedRequest,
    ) -> Result<(), String> {
        if self.worker.is_some() || self.context.application.active().is_some() {
            return Err("Simulation started during execution planning.".into());
        }
        let mut options = self
            .options
            .clone()
            .ok_or("Receiver options were cleared.")?;
        options.execution_policy = policy;
        let guard = metadata::reserve_options(Some(&options), self.context.application.budget())?;
        let key = self
            .context
            .application
            .configure_downstream_if(expected, true)
            .map_err(application_error)?;
        self.accept_generation(key);
        self.options = Some(options);
        self.options_guard = guard;
        self.plan = Some(plan);
        self.request = Some(request);
        Ok(())
    }

    fn execution_state(&self) -> Value {
        let policy = self
            .options
            .as_ref()
            .map(|options| options.execution_policy)
            .unwrap_or_default();
        let progress = match &self.worker {
            Some(worker) => worker.execution_progress(),
            None => latest(&self.context).map(|result| {
                (
                    result.backend().inputs().profile.profile_id().value(),
                    result.backend().execution_progress(),
                )
            }),
        };
        let current = self.context.application.snapshot(Direction::Downstream).key;
        let display_rows = |rows: &Option<Rows>| -> Vec<Value> {
            rows.as_ref()
                .filter(|_| self.generation == Some(current))
                .map(|rows| {
                    rows.value()
                        .iter()
                        .map(|(id, plan)| {
                            let mut row = plan_display(plan);
                            row["profile_id"] = id.to_string().into();
                            row
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        };
        json!({"policy":display(policy),"plans":display_rows(&self.execution.rows),"draft_plans":display_rows(&self.execution.draft_rows),"setup_applied":self.execution.setup_applied,"pending":self.execution.pending.is_some(),
            "progress":progress.map(|(id,counts)|{let mut value=display(counts);value["profile_id"]=id.to_string().into();value}),
            "error":self.execution.error.message()})
    }
}
