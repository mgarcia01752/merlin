/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Background plan preparation and atomic adoption for the upstream workbench.
use super::*;
use crate::shared::presentation::execution::{display, parse_entry, plan_display};
use crate::upstream::PreparedSession;
use merlin::common::{ExecutionPlan, Project};
use serde_json::{json, Value};

/// Indexed native allocation previews for the finite DOCSIS IUC inventory.
pub(super) type IucPlans = [Option<ExecutionPlan>; crate::upstream::transmit_iuc::IUC_CODEPOINTS];

/// Couples a calculated execution plan to any session prepared for Apply.
pub(super) struct Candidate {
    pub(super) iuc_plans: IucPlans,
    pub(super) plan: ExecutionPlan,
    pub(super) session: Option<PreparedSession>,
}

/// Explain a rejected native plan at the editor using the original public diagnostic field.
pub(super) fn planning_error(
    error: merlin::upstream::ApiError,
    policy: merlin::common::ExecutionPolicy,
) -> String {
    use merlin::upstream::{ApiError, PhyError};

    let Some(bits) = policy.requested_bits() else {
        return error.to_string();
    };
    let ApiError::Domain(cause) = &error else {
        return error.to_string();
    };
    match cause {
        PhyError::ResourceLimit {
            field: "experiment.schedule_extent",
        } => {
            format!("The physical schedule for {bits} bits exceeds the range of the simulator’s time or position counters. Enter a smaller amount.")
        }
        PhyError::ResourceLimit { field } => {
            let resource = match *field {
                "experiment.payload_grants" => "the synthetic grant limit",
                "experiment.samples" | "experiment.received_samples" => {
                    "the waveform sample budget"
                }
                "experiment.result_decisions" => "the retained decoder decision budget",
                "experiment.demapper_work" => "the demapper processing budget",
                _ => return error.to_string(),
            };
            format!("The requested {bits} bits exceed {resource} for this configuration. Enter a smaller amount or select Allocation to use the configured grants. ({field})")
        }
        PhyError::InvalidInput {
            field: "experiment.payload_capacity",
        } => {
            format!("The current grant carries no payload. Select a transmitting grant before requesting {bits} bits. (experiment.payload_capacity)")
        }
        _ => error.to_string(),
    }
}

impl Model {
    /// Calculates an upstream preview and optionally prepares its accepted project revision.
    /// # Arguments
    /// * `entry` - Exact decimal text and unit, or blank for the accepted policy.
    /// * `apply` - Adopt only after the public planner and session admission pass.
    /// # Returns
    /// Unit after queueing. A rejected request leaves the prior project intact.
    pub(crate) fn execution_control(&mut self, entry: &str, apply: bool) -> Result<(), String> {
        let policy = if entry.is_empty() {
            None
        } else {
            Some(parse_entry(entry)?)
        };
        if self.pending.is_some() || self.is_running() || !self.current() {
            return Err("Load an idle upstream workbench before planning.".into());
        }
        let expected = self.key.ok_or("No upstream configuration is loaded.")?;
        let controller = self.controller.take().ok_or("Upstream session is busy.")?;
        let query = preparation::query::controller_query(
            controller,
            self.application.budget().clone(),
            "merlin-upstream-execution-plan",
            move |controller, budget| {
                let reservation = budget
                    .reserve_resources(RetainedResources {
                        payload_bytes: std::mem::size_of::<Retained<Candidate>>(),
                        ..Default::default()
                    })
                    .map_err(|error| format!("{error:?}"))?;
                let (accepted, plan) = controller
                    .inspect(|simulation| {
                        let accepted = simulation.options().execution_policy;
                        let proposed = policy.unwrap_or(accepted);
                        simulation
                            .execution_plan(proposed)
                            .map(|plan| (accepted, plan))
                            .map_err(|error| planning_error(error, proposed))
                    })
                    .map_err(|error| format!("{error:?}"))??;
                let session = if apply && accepted != plan.policy {
                    // Reuse public project restoration to preserve original measured and Basic lineage.
                    let document = controller.project_document()?;
                    let project =
                        Project::from_bytes(&document).map_err(|error| error.to_string())?;
                    Some(PreparedSession::from_project_with_policy(
                        &project,
                        budget,
                        Some(plan.policy),
                    )?)
                } else {
                    None
                };
                Ok(reservation.retain(Candidate {
                    plan,
                    session,
                    iuc_plans: Default::default(),
                }))
            },
        );
        match query {
            Ok((owner, receiver)) => {
                self.execution_plan = None;
                self.pending = Some(Pending::Execution {
                    purpose: simulation_setup::Purpose::ExistingControl,
                    expected,
                    receiver,
                    owner,
                });
                self.preparation_cancelled = false;
                self.error = Default::default();
                Ok(())
            }
            Err((controller, error)) => {
                self.controller = Some(controller);
                Err(error)
            }
        }
    }

    /// Publishes a completed plan for its original owner and adopts an optional idle candidate.
    /// # Arguments
    /// * `expected` - Upstream session revision captured before dispatch.
    /// * `candidate` - Worker-admitted scalar preview and optional replacement session.
    /// # Returns
    /// Unit after verifying the guard, or a stale-revision error preserving accepted data.
    pub(super) fn adopt_execution(
        &mut self,
        expected: SessionKey,
        candidate: Retained<Candidate>,
        purpose: simulation_setup::Purpose,
    ) -> Result<(), WorkerFailure> {
        if self.application.snapshot(Direction::Upstream).key != expected {
            return Err(WorkerFailure::Static(
                "Upstream configuration changed during planning.",
            ));
        }
        let (candidate, _guard) = candidate.into_parts();
        let key = if let Some(session) = candidate.session {
            if session.transmit_iuc.selected != self.transmit_iuc.selected
                && self.application.active().is_some()
            {
                return Err(WorkerFailure::Static(
                    "A simulation started during IUC selection. The previous selection is still active.",
                ));
            }
            let result = if purpose.is_setup() {
                self.application.configure_idle_upstream_if(expected, true)
            } else {
                self.application.configure_upstream_if(expected, true)
            };
            let key = result.map_err(|error| self.admit_error(format!("{error:?}")))?;
            self.install_edited_session(key, session);
            self.report = None;
            self.grid = None;
            self.instrument = None;
            self.grid_status = ObservationStatus::Unavailable;
            self.instrument_status = ObservationStatus::Unavailable;
            if self.draft.is_some() {
                self.draft_outcome = drafts::Outcome::Stale;
            }
            key
        } else {
            expected
        };
        self.execution_plan = Some((key, candidate.plan));
        self.error = Default::default();
        Ok(())
    }

    /// Projects only scalar plan and live or terminal observations for the current generation.
    /// # Returns
    /// Exact decimal text, pending status and original errors. Missing data stays absent.
    pub(crate) fn execution_status(&self) -> Value {
        let key = self.application.snapshot(Direction::Upstream).key;
        let plan = self
            .execution_plan
            .as_ref()
            .filter(|(owner, _)| *owner == key)
            .map(|(_, plan)| plan);
        let accepted = self
            .current()
            .then_some(self.batch_policy.or(self.transmit_iuc.policy))
            .flatten();
        let progress = self
            .controller
            .as_ref()
            .and_then(UpstreamController::progress)
            .map(|(_, snapshot)| snapshot.execution)
            .or_else(|| {
                self.report
                    .as_ref()
                    .filter(|(token, _)| token.key == key)
                    .map(|(_, report)| report.value().execution)
            });
        json!({"policy":accepted.map(display), "plans":plan.into_iter().map(plan_display).collect::<Vec<_>>(),
            "progress":progress.map(display),"pending":matches!(self.pending,Some(Pending::Execution{..})),
            "error":self.error.message()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upstream::workbench::tests::{configured, wait_for};
    use merlin::common::ExecutionPolicy;
    const ENTRY: &str = r#"{"mode":"payload","value":"1500","unit":"bytes"}"#;

    #[test]
    fn rejected_payload_explains_the_native_limit_and_accepts_a_corrected_entry() {
        let mut model = configured(ApplicationSessions::desktop().unwrap());
        let original = model.key;
        // The bit count fits the input type, but this project's physical sample count cannot.
        let oversized = json!({"mode":"payload","value":u64::MAX.to_string(),"unit":"bits"});
        model
            .execution_control(&oversized.to_string(), true)
            .unwrap();
        wait_for(|| model.poll()["preparing"] == false);
        let status = model.execution_status();
        let message = status["error"].as_str().unwrap();
        assert!(
            message.contains(&u64::MAX.to_string()) && message.contains("smaller amount"),
            "{message}"
        );
        assert_eq!(model.key, original);
        assert_eq!(status["policy"]["mode"], "allocation");

        let hundred_mib = r#"{"mode":"payload","value":"100","unit":"mib"}"#;
        model.execution_control(hundred_mib, true).unwrap();
        wait_for(|| model.poll()["preparing"] == false);
        assert_eq!(model.execution_status()["error"], "");
        assert_eq!(
            model.execution_status()["policy"]["requested_bits"],
            "838860800"
        );
    }

    #[test]
    fn preview_apply_save_reopen_and_run_match_actual_meaningful_bits() {
        let application = ApplicationSessions::desktop().unwrap();
        let other = application.snapshot(Direction::Downstream);
        let mut model = configured(application.clone());
        let original = model.key;
        model.execution_control(ENTRY, false).unwrap();
        wait_for(|| model.poll()["preparing"] == false);
        assert_eq!(model.key, original);
        assert_eq!(model.execution_status()["policy"]["mode"], "allocation");
        let preview = model.execution_status()["plans"][0].clone();
        assert_eq!(preview["requested_bytes"], "1500");
        assert_eq!(preview["policy"]["requested_bits"], "12000");
        model.execution_control(ENTRY, true).unwrap();
        wait_for(|| model.poll()["preparing"] == false);
        assert_ne!(model.key, original, "{}", model.state());
        assert_eq!(model.execution_status()["plans"][0], preview);
        let document = model
            .controller
            .as_ref()
            .unwrap()
            .project_document()
            .unwrap();
        let project = Project::from_bytes(&document).unwrap();
        let restored = project.upstream_simulation().unwrap();
        assert_eq!(
            restored.options().execution_policy,
            ExecutionPolicy::Payload {
                requested_bits: 12000
            }
        );
        model.start().unwrap();
        wait_for(|| model.poll()["busy"] == false);
        let status = model.execution_status();
        for counter in [
            "requested_bits",
            "generated_bits",
            "transmitted_bits",
            "recovered_bits",
            "compared_bits",
        ] {
            assert_eq!(status["progress"][counter], "12000", "{counter}: {status}");
        }
        assert_eq!(status["progress"]["error_bits"], "0");
        assert_eq!(status["progress"]["untransmitted_bits"], "0");
        assert_eq!(other, application.snapshot(Direction::Downstream));
    }
}
