/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Full-loop preparation and execution delegate every scientific stage to existing owners.
use super::*;
use crate::common::constants::DEFAULT_CONTINUOUS_PRBS15_SEED;
use crate::{
    scenario::document::ScenarioDocument,
    simulation::{
        channel::{
            config::ChannelSchedule,
            job::{run_notified_with_cancellation, JobInput},
            measurement::{captured_layout, MeasurementSelection},
            ChannelJobLimits, ChannelRunSettings,
        },
        test_points::TestPointProbe,
    },
};
use merlin_api::{retention_support::RetainedPayload, RetainedFootprint};

/// Reusable frozen single-profile request, separate from legacy controller-owned experiments.
#[derive(Clone)]
pub struct FullLoopRequest {
    pub(super) settings: Arc<ChannelRunSettings>,
    pub(super) schedule: ChannelSchedule,
    pub(super) options: FullLoopOptions,
    pub(super) inputs: FullLoopInputs,
    pub(super) observation_policy: Option<FullLoopObservationPolicy>,
    pub(super) response_tolerance: AssociationTolerance,
    pub(super) independent_response: bool,
}
impl FullLoopRequest {
    pub(super) fn prepare(inputs: FullLoopInputs, options: FullLoopOptions) -> ApiResult<Self> {
        Self::prepare_with_response_tolerance(inputs, options, None)
    }

    /// Admits either the existing shared tolerance or an explicit independent H policy.
    /// # Arguments
    /// * `inputs`, `options` - Owned accepted scientific inputs and execution limits.
    /// * `response_tolerance` - Explicit H/profile tolerance, or None for legacy sequence reuse.
    /// # Returns
    /// Frozen idle request without source/RNG advancement.
    /// # Errors
    /// Preserves existing scientific, association and resource admission failures.
    pub(super) fn prepare_with_response_tolerance(
        inputs: FullLoopInputs,
        options: FullLoopOptions,
        response_tolerance: Option<AssociationTolerance>,
    ) -> ApiResult<Self> {
        Self::prepare_until(inputs, options, response_tolerance, &|| false)
    }

    /// Prepares an admitted request under a caller's finite placement budget.
    /// # Arguments
    /// * `inputs`, `options` - Owned accepted inputs and scientific run options.
    /// * `response_tolerance` - Optional independent channel-response admission.
    /// * `stop` - Host cancellation or deadline checked during physical placement.
    /// # Returns
    /// A frozen request with the complete accepted payload placement.
    /// # Errors
    /// Returns admission, resource-limit or cancelled preflight errors before execution.
    pub(super) fn prepare_until(
        inputs: FullLoopInputs,
        options: FullLoopOptions,
        response_tolerance: Option<AssociationTolerance>,
        stop: &impl Fn() -> bool,
    ) -> ApiResult<Self> {
        options.validate()?;
        inputs.transmission.check_profile(&inputs.profile)?;
        let playback = inputs
            .measurements
            .full_loop_playback(&inputs.transmission, &inputs.profile)?;
        let independent_response = response_tolerance.is_some();
        let response_tolerance =
            response_tolerance.unwrap_or(AssociationTolerance::new(playback.tolerance_seconds)?);
        inputs.transmission.check_response(
            &inputs.profile,
            inputs.response.as_ref(),
            response_tolerance,
        )?;
        let settings = inputs.transmission.settings();
        let mut run = ChannelRunSettings::new(
            settings.clone(),
            captured_layout(&inputs.profile.profile, settings)?,
        );
        run.source = inputs.source.configuration.clone();
        // File mode never clocks this fallback; finite fill keeps its independently chosen seed.
        run.prbs_seed = inputs
            .source
            .prbs_seed()
            .map_or(DEFAULT_CONTINUOUS_PRBS15_SEED, |seed| seed.value());
        run.duration = std::time::Duration::from_millis(options.duration_ms);
        run.max_iterations = options.max_iterations;
        run.receiver_mode = options.receiver_mode;
        run.mce = options.mce.clone();
        run.impairments.additional_loss = inputs.channel.settings().additional_loss.clone();
        run.impairments.power = inputs.channel.settings().power.clone();
        let scenario = ScenarioDocument {
            schema_version: 1,
            protocol: ProtocolScope::Docsis31,
            profiles: vec![inputs.profile.profile.clone()],
            frames: playback.frames.clone(),
            channels: inputs
                .response
                .iter()
                .map(|response| response.frame.clone())
                .collect(),
        };
        MeasurementSelection {
            use_rxmer_noise: true,
            transitions: vec![],
            frame_index: 0,
            profile_id: inputs.profile.profile_id().value(),
            // Explicit H admission uses its own profile/epoch policy above. The
            // legacy path retains the original first-RxMER/H association check.
            channel_index: if independent_response {
                None
            } else {
                inputs.response.as_ref().map(|_| 0)
            },
            tolerance_seconds: playback.tolerance_seconds,
            noise_seed: options.noise_seed,
        }
        .apply(&scenario, &mut run)?;
        if independent_response {
            run.impairments.response = inputs.response.as_ref().map(|value| value.frame.clone());
        }
        // A captured FIR or designer must see the independently admitted H before fitting.
        run.channel_filter = inputs.channel.settings().filter.clone();
        run.playback = Some(playback);
        run.constellation = options.constellation.clone();
        run.protected_constellation = options.protected_constellation.clone();
        // MeasurementSelection also validates its intermediate configuration. Admit
        // the payload policy once, after all source/profile/measurement choices are final.
        run.execution_policy = options.execution_policy;
        let schedule = run.admit_until(
            std::time::Duration::from_millis(super::options::MAX_FULL_LOOP_DURATION_MS),
            stop,
        )?;
        Ok(Self {
            settings: Arc::new(run),
            schedule,
            options,
            inputs,
            observation_policy: None,
            response_tolerance,
            independent_response,
        })
    }

    /// Applies a candidate execution policy without changing this frozen request.
    ///
    /// # Arguments
    /// * `policy` - Allocation or a bounded meaningful payload.
    /// # Returns
    /// Independent validated request retaining the original inputs and observations.
    /// # Errors
    /// Returns the native source, geometry, playback or work-limit error.
    pub fn with_execution_policy(&self, policy: merlin_api::ExecutionPolicy) -> ApiResult<Self> {
        self.with_execution_policy_until(policy, &|| false)
    }

    /// Revalidates the frozen profile under a candidate policy with a cooperative stop.
    ///
    /// # Arguments
    /// * `policy` - Candidate execution policy.
    /// * `stop` - Checked before each planned symbol for cancellation or deadline.
    /// # Returns
    /// Independently validated immutable request; source and observation policy are preserved.
    /// # Errors
    /// Reports policy, resource or cooperative planning cancellation failures.
    pub fn with_execution_policy_until(
        &self,
        policy: merlin_api::ExecutionPolicy,
        stop: &impl Fn() -> bool,
    ) -> ApiResult<Self> {
        if self.options.execution_policy == policy {
            return Ok(self.clone());
        }
        let mut options = self.options.clone();
        options.execution_policy = policy;
        options.validate()?;
        let mut settings = (*self.settings).clone();
        settings.execution_policy = policy;
        let schedule = settings.admit_until(
            std::time::Duration::from_millis(super::options::MAX_FULL_LOOP_DURATION_MS),
            stop,
        )?;
        Ok(Self {
            settings: Arc::new(settings),
            schedule,
            options,
            ..self.clone()
        })
    }

    /// Plans payload placement for this frozen downstream profile without running TX or RX.
    ///
    /// # Returns
    /// Meaningful capacity, word accounting and source-domain symbol time.
    /// # Errors
    /// Rejects payload or timing limits and incompatible accepted sources.
    pub fn execution_plan(&self) -> ApiResult<merlin_api::ExecutionPlan> {
        self.execution_plan_until(&|| false)
    }

    /// Plans with an optional GUI/job deadline, checked per physical packing step.
    /// # Arguments
    /// * `stop` - Returns true when the caller cancels or exceeds its time budget.
    /// # Returns
    /// The same profile-specific schedule as execution_plan.
    /// # Errors
    /// Preserves work-limit, cancellation and existing source errors.
    pub fn execution_plan_until(
        &self,
        stop: &impl Fn() -> bool,
    ) -> ApiResult<merlin_api::ExecutionPlan> {
        if let Some(admitted) = self.schedule.payload_plan {
            if stop() {
                return Err(crate::error::invalid(
                    crate::simulation::channel::config::PLANNING_CANCELLED,
                )
                .into());
            }
            return Ok(admitted);
        }
        Ok(self.settings.plan_until(
            std::time::Duration::from_millis(super::options::MAX_FULL_LOOP_DURATION_MS),
            stop,
        )?)
    }

    /// Measures this complete immutable root and all reachable retained payloads.
    ///
    /// Counts requested buffer capacity, including spare capacity and private
    /// caches. Shared payloads are counted on every owned Arc edge; ordered
    /// entries and shared roots are reported separately from payload bytes.
    /// Allocator metadata and container/control-block implementation overhead
    /// are excluded. This passive read does not copy payloads or run science.
    ///
    /// # Returns
    /// Current-root metadata including the fixed root exactly once. This is
    /// neither a future-output reservation nor a process-memory bound.
    ///
    /// # Errors
    /// Returns ResourceLimit if retained_footprint arithmetic overflows.
    pub fn retained_footprint(&self) -> ApiResult<merlin_api::RetainedFootprint> {
        merlin_api::retention_support::retained_footprint(self)
            .ok_or_else(|| ApiError::new(ErrorCode::ResourceLimit, "retained_footprint overflow"))
    }

    /// Borrows the frozen exact scientific settings accepted by the original channel owner.
    /// # Returns
    /// Read-only settings; editing caller options/inputs cannot change the prepared run.
    pub fn settings(&self) -> &crate::simulation::channel::ChannelRunSettings {
        &self.settings
    }

    /// Reads independent accepted options for this request.
    /// # Returns
    /// Borrowed immutable policy; run state belongs to a separate one-shot control.
    pub fn options(&self) -> &FullLoopOptions {
        &self.options
    }

    /// Reads the frozen original H/profile epoch-association tolerance.
    /// # Returns
    /// Whole-second tolerance, separate from the retained RxMER sequence tolerance.
    pub fn response_tolerance(&self) -> AssociationTolerance {
        self.response_tolerance
    }

    /// Narrows the active host-runtime budget without reconstructing scientific inputs.
    ///
    /// # Arguments
    /// * `max_runtime_ms` - Positive active host milliseconds, no greater than this request's limit.
    ///
    /// # Returns
    /// Independent idle request sharing immutable settings/inputs/observation policy.
    /// The original request, source, RNG, duration, tolerance and retained-data budgets
    /// remain unchanged. No job starts; paused time remains excluded by the existing runner.
    ///
    /// # Errors
    /// Preserves shared execution-policy validation errors for invalid runtime bounds.
    /// Returns ResourceLimit when an otherwise valid limit would widen this request's budget.
    pub fn with_runtime_limit(&self, max_runtime_ms: u64) -> ApiResult<Self> {
        let mut request = self.clone();
        request.options.max_runtime_ms = max_runtime_ms;
        request.options.validate()?;
        if max_runtime_ms > self.options.max_runtime_ms {
            return Err(ApiError::new(
                ErrorCode::ResourceLimit,
                "Runtime limit cannot exceed the prepared request budget",
            ));
        }
        Ok(request)
    }

    /// Executes the existing bounded full loop synchronously with safe-boundary controls.
    /// # Arguments
    /// * `control` - Fresh direction-specific token; callers dispatch outside their UI loop.
    /// # Returns
    /// Owned complete/partial actual report preserving every completed retained FEC trial.
    /// # Errors
    /// Busy for a used control; existing construction/admission failures otherwise.
    /// Cancel/runtime/step failures after construction return real partial reports.
    pub fn run(&self, control: &FullLoopControl) -> ApiResult<FullLoopResult> {
        let mut probe = self
            .observation_policy
            .as_ref()
            .map_or_else(|| Ok(TestPointProbe::disabled()), |policy| policy.probe())?;
        let mut stages = observations::RetainedStages::new(
            self.observation_policy
                .as_ref()
                .map_or(0, |policy| policy.settings().max_retained_bytes),
        );
        control.begin()?;
        let limits = ChannelJobLimits {
            max_runtime_ms: self.options.max_runtime_ms,
            max_retained_words: self.options.max_retained_words,
        };
        let job = run_notified_with_cancellation(
            JobInput::Prepared(&self.settings, self.schedule.timing),
            &limits,
            &control.stop(),
            control.pause_gate(),
            &mut probe,
            &mut stages,
            |progress| control.progress(progress),
            |paused| control.acknowledge_pause(paused),
        );
        control.finish(job.as_ref().ok());
        Ok(FullLoopResult {
            job: Arc::new(job?),
            inputs: self.inputs.clone(),
            stages: Arc::new(stages),
            observation_policy: self.observation_policy.clone(),
        })
    }
}

impl RetainedPayload for FullLoopRequest {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            settings,
            schedule,
            options,
            inputs,
            observation_policy,
            response_tolerance,
            independent_response,
        } = self;
        merlin_api::retention_support::sum([
            settings.retained_children(),
            schedule.timing.retained_children(),
            schedule.payload_plan.retained_children(),
            options.retained_children(),
            inputs.retained_children(),
            observation_policy.retained_children(),
            response_tolerance.retained_children(),
            independent_response.retained_children(),
        ])
    }
}
