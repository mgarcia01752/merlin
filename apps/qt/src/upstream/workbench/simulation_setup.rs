/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Tentative and accepted plans for the single upstream Simulation Setup editor.
use super::{
    execution_control::{planning_error, Candidate, IucPlans},
    preparation::{query::controller_query, Pending},
    transmit_iuc::prepare_selection,
    Model,
};
use crate::{
    shared::{
        presentation::execution::{parse_entry, plan_display},
        worker_failure::WorkerFailure,
    },
    shell::{presentation::identity, Direction, Retained, RetainedResources, SessionKey},
    upstream::PreparedSession,
};
use merlin::common::{ExecutionPlan, ExecutionPolicy, Project};
use serde_json::{json, Value};

/// Destinations have distinct cancel, preview and publication semantics.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Purpose {
    ExistingControl,
    Preview,
    Apply,
}

impl Purpose {
    pub(super) fn is_setup(self) -> bool {
        self != Self::ExistingControl
    }
}

/// Only fixed scalar plan metadata and a separately admitted diagnostic survive polling.
#[derive(Default)]
pub(super) struct Editor {
    owner: Option<SessionKey>,
    plan: Option<ExecutionPlan>,
    iuc_plans: IucPlans,
    error: WorkerFailure,
    applied: bool,
    selection: Option<super::iuc_batch::Selection>,
    total_policy: Option<ExecutionPolicy>,
}

impl Model {
    /// Previews or atomically applies one proposed transmitting IUC and exact payload policy.
    /// # Arguments
    /// * `iuc`, `entry`, `apply` - Advertised IUC, regular desktop entry JSON and edit action.
    /// * `original` - Opaque native identity captured when this editor opened.
    /// # Returns
    /// Unit after dispatch. Poll publishes the draft plan or the complete accepted pair.
    /// # Errors
    /// Stale, unavailable or active inputs and rejected admission preserve the old run and project.
    pub(crate) fn simulation_setup(
        &mut self,
        iuc: i32,
        entry: &str,
        apply: bool,
        original: &str,
    ) -> Result<(), String> {
        self.ensure_transmit_iuc_idle()?;
        let key = self
            .key
            .filter(|_| self.current())
            .ok_or("Configure the upstream workbench first.")?;
        if identity(key) != original {
            return Err("The upstream project changed. Reopen Simulation Setup.".into());
        }
        let requested = u8::try_from(iuc).map_err(|_| "Invalid upstream IUC.")?;
        if !self.transmit_iuc.available(requested) {
            return Err(format!(
                "IUC {requested} is unavailable for this CM assignment and grant."
            ));
        }
        let policy = parse_entry(entry)?;
        let purpose = if apply {
            Purpose::Apply
        } else {
            Purpose::Preview
        };
        self.queue_setup_pair(key, requested, Some(policy), purpose)
    }

    /// Stages a single private scientific candidate against its original project identity.
    /// # Arguments
    /// * `expected`, `iuc`, `policy` - Exact source and proposed pair. None retains its policy.
    /// * `purpose` - Consumer and publication rule for this bounded worker.
    /// # Returns
    /// Unit once the idle owner is held by the existing asynchronous preparation transport.
    /// # Errors
    /// Source, slot or thread admission failure restores the original controller.
    pub(super) fn queue_setup_pair(
        &mut self,
        expected: SessionKey,
        iuc: merlin::upstream::IntervalUsageCode,
        policy: Option<ExecutionPolicy>,
        purpose: Purpose,
    ) -> Result<(), String> {
        let controller = self.controller.take().ok_or("Upstream session is busy.")?;
        let selection = self.setup_selection;
        let query = controller_query(
            controller,
            self.application.budget().clone(),
            "merlin-upstream-simulation-setup",
            move |controller, budget| {
                let reservation = budget
                    .reserve_resources(RetainedResources {
                        payload_bytes: std::mem::size_of::<Retained<Candidate>>(),
                        ..Default::default()
                    })
                    .map_err(|error| format!("{error:?}"))?;
                let mut iuc_plans = IucPlans::default();
                let (plan, mut session, change_policy_only) = controller
                    .inspect_with_source(|simulation, measured| {
                        let config = simulation
                            .configuration()
                            .ok_or("Configure the upstream workbench first.")?;
                        let accepted = simulation.options().execution_policy;
                        let proposed = policy.unwrap_or(accepted);
                        if let Some(selection) = selection {
                            for id in selection.iucs().filter(|id| *id != iuc) {
                                let share = selection.policy(id, proposed)?;
                                let member =
                                    if id == config.us_configuration.selected_profile().iuc() {
                                        simulation
                                            .execution_plan(share)
                                            .map_err(|e| planning_error(e, share))?
                                    } else {
                                        prepare_selection(simulation, measured, id, share, budget)?
                                            .execution_plan()?
                                    };
                                iuc_plans[usize::from(id)] = Some(member);
                            }
                        }
                        let proposed = selection
                            .map_or(Ok(proposed), |selection| selection.policy(iuc, proposed))?;
                        if config.us_configuration.selected_profile().iuc() == iuc {
                            let plan = simulation
                                .execution_plan(proposed)
                                .map_err(|error| planning_error(error, proposed))?;
                            return Ok::<_, String>((plan, None, proposed != accepted));
                        }
                        // Admit the changed IUC directly under the proposed policy. Neither
                        // intermediate combination is required to fit the user's resource limits.
                        let session =
                            prepare_selection(simulation, measured, iuc, proposed, budget)?;
                        let plan = session.execution_plan()?;
                        Ok((plan, Some(session), false))
                    })
                    .map_err(|error| format!("{error:?}"))??;
                if purpose == Purpose::Preview {
                    session = None;
                } else if change_policy_only {
                    // A policy-only edit also works with immutable captured controls.
                    let bytes = controller.project_document()?;
                    let project = Project::from_bytes(&bytes).map_err(|error| error.to_string())?;
                    session = Some(PreparedSession::from_project_with_policy(
                        &project,
                        budget,
                        Some(plan.policy),
                    )?);
                }
                if selection.is_some() {
                    iuc_plans[usize::from(iuc)] = Some(plan);
                }
                Ok(reservation.retain(Candidate {
                    plan,
                    session,
                    iuc_plans,
                }))
            },
        );
        match query {
            Ok((owner, receiver)) => {
                self.pending = Some(Pending::Execution {
                    expected,
                    purpose,
                    owner,
                    receiver,
                });
                self.preparation_cancelled = false;
                if purpose.is_setup() {
                    self.setup = Editor {
                        owner: Some(expected),
                        selection,
                        total_policy: policy,
                        ..Default::default()
                    };
                } else {
                    self.error = Default::default();
                }
                Ok(())
            }
            Err((controller, error)) => {
                self.controller = Some(controller);
                Err(error)
            }
        }
    }

    /// Delivers the editor's preview or final admission without publishing another worker's result.
    /// # Arguments
    /// * `expected`, `purpose`, `candidate` - Exact prepared owner and typed worker completion.
    /// # Returns
    /// The editor owns its own errors. Cancelled and failed work leaves the accepted plan intact.
    pub(super) fn finish_simulation_setup(
        &mut self,
        expected: SessionKey,
        purpose: Purpose,
        candidate: Result<Retained<Candidate>, WorkerFailure>,
    ) {
        if self.preparation_cancelled {
            self.setup = Default::default();
            return;
        }
        let result = candidate.and_then(|candidate| {
            if self.application.snapshot(Direction::Upstream).key != expected {
                return Err(WorkerFailure::Static(
                    "The upstream project changed during Simulation Setup.",
                ));
            }
            if self.application.active().is_some() {
                return Err(WorkerFailure::Static(
                    "A simulation is active. Simulation Setup is read-only.",
                ));
            }
            let plan = candidate.value().plan;
            let iuc_plans = candidate.value().iuc_plans;
            if purpose == Purpose::Apply {
                let selection = self.setup.selection;
                let total_policy = self.setup.total_policy;
                let updates_science = candidate.value().session.is_some();
                let saved = selection.zip(total_policy).map(|(s, policy)| {
                    merlin::common::IucRunSelection {
                        checked_mask: s.mask,
                        payload_scope: s.scope,
                        policy,
                    }
                });
                if !updates_science
                    && self
                        .controller
                        .as_ref()
                        .is_some_and(|owner| owner.iuc_run_selection != saved)
                {
                    self.application
                        .mark_project_dirty(Direction::Upstream)
                        .map_err(|error| self.admit_error(format!("{error:?}")))?;
                }
                self.adopt_execution(expected, candidate, purpose)?;
                if let Some(controller) = self.controller.as_mut() {
                    controller.iuc_run_selection = saved;
                }
                self.checked_iucs = selection;
                self.batch_policy = selection.and(total_policy);
            }
            Ok((plan, iuc_plans))
        });
        match result {
            Ok((plan, iuc_plans)) => {
                self.setup = Editor {
                    owner: self.key,
                    plan: Some(plan),
                    iuc_plans,
                    applied: purpose == Purpose::Apply,
                    ..Default::default()
                };
            }
            Err(error) => {
                self.setup = Editor {
                    owner: Some(expected),
                    error,
                    ..Default::default()
                };
            }
        }
    }

    /// Discards the editor's preview and suppresses only its pending adoption.
    /// # Returns
    /// No project change, source advancement or simulation cancellation.
    pub(crate) fn cancel_simulation_setup(&mut self) {
        if matches!(self.pending,Some(Pending::Execution {purpose,..}) if purpose.is_setup()) {
            self.preparation_cancelled = true;
        }
        self.setup = Default::default();
    }

    /// Reads ephemeral popup results separately from the accepted Plan / Progress view.
    /// # Returns
    /// The editor's scoped status, lossless scalar preview and confirmed apply outcome.
    pub(crate) fn simulation_setup_status(&self) -> Value {
        let current = self
            .setup
            .owner
            .is_some_and(|owner| self.application.snapshot(Direction::Upstream).key == owner);
        let pending = !self.preparation_cancelled
            && matches!(self.pending,Some(Pending::Execution{purpose,..}) if purpose.is_setup());
        let plans: Vec<_> = self
            .setup
            .iuc_plans
            .iter()
            .enumerate()
            .filter_map(|(iuc, plan)| {
                let mut row = plan_display(plan.as_ref().filter(|_| current)?);
                row["iuc"] = iuc.into();
                Some(row)
            })
            .collect();
        json!({"iuc_plans":plans,"pending":pending,"error":self.setup.error.message(),"plan":self.setup.plan.as_ref().filter(|_| current).map(plan_display),"applied":current && self.setup.applied})
    }
}

#[cfg(test)]
#[path = "simulation_setup_tests.rs"]
mod tests;
