/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local crate ownership and shared DSP/FEC imports.
 */
//! Whole-job admission, separate from normative per-stage geometry.
use crate::{
    configuration::{ReceiverConfig, UsConfiguration, MAX_JOB_SAMPLES, SAMPLE_RATE_HZ},
    error::{invalid, limit},
    grant::{select, GrantPlan},
    resources::ResourcePlan,
    signal_processing::PreEqBank,
    source::Prbs15,
    types::Iq,
    PhyResult,
};
use merlin_api::{
    retention_support::{sum, RetainedPayload},
    ExecutionPlan, ExecutionPolicy, RetainedFootprint,
};
use serde::Serialize;

/// Frozen source/configuration/receiver request; normal RX sees only its views.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ExperimentConfig {
    /// Accepted synthetic channel/profile/grant settings.
    pub us_configuration: UsConfiguration,
    /// Nonzero continuous PRBS15 payload seed; never passed to normal RX.
    pub source_seed: merlin_dsp::prbs15::PrbsSeed,
    /// Transmitter-only static corrective bank, not a channel estimate.
    pub pre_eq: PreEqBank,
    /// Explicit synthetic per-symbol replay, independently preflighted in full.
    pub pre_eq_updates: Option<crate::measurements::PreEqPlayback>,
    /// Explicit synthetic equalized-probe-reference residual target selection.
    pub rxmer: Option<crate::measurements::RxmerPlayback>,
    /// Explicit configured timing/estimator/reference-confidence policies.
    pub receiver: ReceiverConfig,
    /// Separate synthetic H/noise/timing configuration, never supplied to RX.
    pub channel: crate::channel::ChannelConfig,
    /// Explicit observation silence outside prefix and terminal tail support.
    pub guards: crate::configuration::GuardIntervals,
}

impl ExperimentConfig {
    /// Composes accepted `us_configuration`, `source_seed` and `receiver` policies.
    ///
    /// Returns a frozen synthetic request with normative unity Pre-EQ defaults.
    /// Rejects invalid source seed without beginning any processing.
    pub fn new(
        us_configuration: UsConfiguration,
        source_seed: merlin_dsp::prbs15::PrbsSeed,
        receiver: ReceiverConfig,
    ) -> PhyResult<Self> {
        Prbs15::new(source_seed)?;
        let pre_eq = PreEqBank::unity(&us_configuration);
        Ok(Self {
            us_configuration,
            source_seed,
            pre_eq,
            pre_eq_updates: None,
            rxmer: None,
            receiver,
            channel: crate::channel::ChannelConfig::default(),
            guards: Default::default(),
        })
    }
    /// Validates all mutable public candidate fields before accepting a request.
    ///
    /// Returns unit; rejects invalid source, bank reset identity or resource plan.
    /// Neither the source nor a receiver is started by admission.
    pub fn validate(&self) -> PhyResult<()> {
        self.channel.validate()?;
        self.guards
            .validate(self.us_configuration.grant().epoch_sample)?;
        if let Some(plan) = &self.pre_eq_updates {
            plan.validate(&self.us_configuration, &self.pre_eq)?;
        }
        if let Some(playback) = &self.rxmer {
            playback.validate_model(&self.us_configuration)?;
            if self.channel.taps != [Iq { re: 1.0, im: 0.0 }]
                || self.channel.noise_variance != 0.0
                || self.channel.delay_samples != 0
                || self.channel.phase_radians != 0.0
                || self.channel.frequency_offset_hz != 0.0
                || !self.pre_eq.is_unity()
                || self
                    .pre_eq_updates
                    .as_ref()
                    .is_some_and(|plan| !plan.all_unity())
            {
                return Err(crate::PhyError::Unsupported {
                    field: "rxmer.channel_composition",
                });
            }
        }
        Prbs15::new(self.source_seed)?;
        ResourcePlan::new(&self.us_configuration)?;
        self.pre_eq.apply(
            &self.us_configuration,
            &vec![Iq::default(); self.us_configuration.waveform().numerology().fft_len()],
        )?;
        Ok(())
    }
}

/// Maximum explicit allocation repetitions admitted from a caller or saved project.
const MAX_CONFIGURED_GRANTS: usize = 256;
const MAX_DECISIONS: usize = 16_777_216;
const MAX_DEMAPPER_WORK: usize = 268_435_456;
/// Detail prefix for payload schedules that exceed the historical whole-job budgets.
const STREAMED_GRANT_DETAILS: usize = 8;
const NANOS_PER_SECOND: u128 = 1_000_000_000;

/// Converts sample coverage to its ceiling duration on the accepted upstream sample clock.
pub(crate) fn sample_duration_ns(samples: usize) -> PhyResult<u64> {
    u64::try_from((samples as u128 * NANOS_PER_SECOND).div_ceil(u128::from(SAMPLE_RATE_HZ)))
        .map_err(|_| limit("experiment.schedule_extent"))
}

/// Checks that the required grants fit and returns the largest affordable window.
/// An empty grant consumes none of this resource.
fn grant_window(
    units_per_grant: usize,
    budget: usize,
    required_grants: usize,
    field: &'static str,
) -> PhyResult<usize> {
    let available = budget.checked_div(units_per_grant).unwrap_or(usize::MAX);
    if required_grants > available {
        return Err(limit(field));
    }
    Ok(available)
}

/// Finite caller budgets; maxima are application policy, not modem requirements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExperimentOptions {
    /// Independent run intent. Allocation preserves the explicit repeated grant count.
    #[serde(default, skip_serializing_if = "ExecutionPolicy::is_allocation")]
    pub execution_policy: ExecutionPolicy,
    /// Explicit sequential grants; never a capture Cartesian product.
    pub grants: usize,
    /// Received sample budget including channel support. Applies across all grants in
    /// allocation mode or when explicitly lowered. The default bounds one payload grant.
    pub maximum_samples: usize,
    /// External transport split, 1..65536 samples, independent of symbols.
    pub chunk_samples: usize,
    /// Active timeout, 1..300000 ms, per grant on extended payloads and per job otherwise.
    pub timeout_ms: u64,
    /// Total retained passive I/Q observations across all taps, 0..65536.
    pub retained_points: usize,
    /// Explicit selected test points; history for other taps remains unavailable.
    pub retained_taps: Vec<crate::instruments::Tap>,
}

impl Default for ExperimentOptions {
    /// Supplies one grant, 4096-sample chunks, 30 seconds and bounded observations.
    ///
    /// Returned settings do not execute work or implicitly load configuration.
    fn default() -> Self {
        Self {
            execution_policy: ExecutionPolicy::Allocation,
            grants: 1,
            maximum_samples: MAX_JOB_SAMPLES,
            chunk_samples: 4096,
            timeout_ms: 30_000,
            retained_points: 4096,
            retained_taps: vec![
                crate::instruments::Tap::TxOutput,
                crate::instruments::Tap::RxEqualized,
            ],
        }
    }
}

impl ExperimentOptions {
    /// Checks caller-controlled budgets before allocation or run admission.
    ///
    /// Returns unit; rejects zero/oversized counts and unsupported durations.
    pub fn validate(&self) -> PhyResult<()> {
        crate::instruments::ObservationStore::new(self.retained_points, &self.retained_taps)?;
        if matches!(
            self.execution_policy,
            ExecutionPolicy::Payload { requested_bits: 0 }
        ) {
            return Err(invalid("experiment.requested_bits"));
        }
        if !(1..=MAX_CONFIGURED_GRANTS).contains(&self.grants)
            || !(1..=MAX_JOB_SAMPLES).contains(&self.maximum_samples)
            || !(1..=65536).contains(&self.chunk_samples)
            || !(1..=300_000).contains(&self.timeout_ms)
            || self.retained_points > 65536
        {
            return Err(limit("experiment.options"));
        }
        Ok(())
    }
}

/// Pure admission/readiness snapshot, not a completed experiment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExperimentPreview {
    /// Direction-neutral passive schedule, overhead and duration at the TX sample plane.
    pub execution: ExecutionPlan,
    /// Shared complete single-grant FEC/bit-role layout.
    pub grant_plan: GrantPlan,
    /// Finite cumulative emitted waveform samples including tails.
    pub scheduled_samples: usize,
    /// Received support after synthetic causal response/delay drain.
    pub received_samples: usize,
    /// Cumulative meaningful PRBS source positions planned across grants.
    pub source_bits: usize,
    /// Cumulative codeword trials, excluding no-transmission grants.
    pub codewords: usize,
    /// Number of initial grants whose full decision detail fits the admitted window.
    #[serde(skip)]
    pub(crate) retained_grants: usize,
    /// All retained profile identifiers, without hardcoded catalogs.
    pub profile_ids: Vec<u16>,
}

impl ExperimentPreview {
    /// Estimates meaningful PHY payload throughput over all scheduled transmit samples.
    ///
    /// Includes prefix, roll-off tail and configured guards. Receiver channel drain,
    /// host runtime and decoded goodput do not enter this pre-execution measurement.
    pub fn estimated_payload_bps(&self) -> Option<crate::types::PayloadBitsPerSecond> {
        (self.scheduled_samples > 0).then(|| {
            self.source_bits as f64 * f64::from(SAMPLE_RATE_HZ) / self.scheduled_samples as f64
        })
    }

    /// Returns the gross occupied coded positions per emitted second, including grant pad.
    ///
    /// This scheduled coding rate includes parity and differs from meaningful source throughput.
    pub fn estimated_coded_bps(&self) -> Option<crate::types::CodedBitsPerSecond> {
        let grants = self.scheduled_grants().ok()?;
        let bits = self.grant_plan.capacity_bits.checked_mul(grants)?;
        (self.scheduled_samples > 0)
            .then(|| bits as f64 * f64::from(SAMPLE_RATE_HZ) / self.scheduled_samples as f64)
    }

    /// Estimates meaningful bits per elapsed schedule second between the first and last emitted samples.
    ///
    /// Inter-grant receiver drain delays the next TX epoch; the final receiver-only drain is excluded.
    pub fn estimated_schedule_bps(&self) -> Option<crate::types::PayloadBitsPerSecond> {
        let grants = self.scheduled_grants().ok()?;
        let final_drain = self.received_samples.checked_sub(self.scheduled_samples)? / grants;
        let interval = self.received_samples.checked_sub(final_drain)?;
        (interval > 0)
            .then(|| self.source_bits as f64 * f64::from(SAMPLE_RATE_HZ) / interval as f64)
    }

    /// Obtains the finite admitted grant count for execution and report audit.
    pub(crate) fn scheduled_grants(&self) -> PhyResult<usize> {
        self.execution
            .grants
            .and_then(|n| usize::try_from(n).ok())
            .filter(|&n| {
                n > 0 && (!self.execution.policy.is_allocation() || n <= MAX_CONFIGURED_GRANTS)
            })
            .ok_or_else(|| invalid("experiment.scheduled_grants"))
    }

    /// Returns the maximum number of initial grant reports retained in this schedule.
    /// Previously admissible schedules preserve their complete per-grant detail.
    pub(crate) fn retained_grant_limit(&self) -> PhyResult<usize> {
        if !(1..=self.scheduled_grants()?).contains(&self.retained_grants) {
            return Err(invalid("experiment.retained_grants"));
        }
        Ok(self.retained_grants)
    }
}

/// Performs aggregate frozen-request admission without source/RNG progress.
///
/// `config` and `options` are borrowed unchanged. Returns pure counts/inventory;
/// rejects overflow, sample/result/numerical-work limits and invalid settings.
pub fn preview(
    config: &ExperimentConfig,
    options: &ExperimentOptions,
) -> PhyResult<ExperimentPreview> {
    config.validate()?;
    options.validate()?;
    let us = &config.us_configuration;
    let resources = ResourcePlan::new(us)?;
    let plan = select(resources.grant_bits)?;
    let requested_bits = options
        .execution_policy
        .requested_bits()
        .map(usize::try_from)
        .transpose()
        .map_err(|_| limit("experiment.schedule_extent"))?;
    let grants = match requested_bits {
        Some(bits) if plan.source_bits > 0 => bits.div_ceil(plan.source_bits),
        Some(_) => return Err(invalid("experiment.payload_capacity")),
        None => options.grants,
    };
    let total = |per_grant: usize| {
        per_grant
            .checked_mul(grants)
            .ok_or_else(|| limit("experiment.schedule_extent"))
    };
    let grant_samples = if plan.transmit {
        us.grant().frames * us.waveform().frame_symbols() * us.waveform().stride()
            + us.waveform().rolloff()
            + config.guards.validate(us.grant().epoch_sample)?
    } else {
        0
    };
    let received_per_grant = if plan.transmit {
        grant_samples + config.channel.extra_samples()?
    } else {
        0
    };
    let allocation = options.execution_policy.is_allocation();
    let active_grants = if allocation { grants } else { 1 };
    let sample_window = grant_window(
        received_per_grant,
        options.maximum_samples,
        if options.maximum_samples < MAX_JOB_SAMPLES {
            grants
        } else {
            active_grants
        },
        "experiment.samples",
    )?;
    let samples = total(grant_samples)?;
    let received = total(received_per_grant)?;
    let scheduled_frames = total(us.grant().frames)?;
    let check_end = |start: u64, count: usize, allocation_field| {
        start.checked_add(count as u64).ok_or_else(|| {
            limit(if allocation {
                allocation_field
            } else {
                "experiment.schedule_extent"
            })
        })
    };
    check_end(
        us.grant().epoch_sample - config.guards.leading as u64,
        received,
        "experiment.end",
    )?;
    check_end(us.grant().id, grants, "experiment.grant_ids")?;
    check_end(
        us.grant().first_frame,
        scheduled_frames,
        "experiment.frame_ids",
    )?;
    let decisions_per_grant = plan
        .codewords
        .iter()
        .map(|word| word.code.parameters().codeword_bits + word.information_bits * 2)
        .sum();
    let decision_window = grant_window(
        decisions_per_grant,
        MAX_DECISIONS,
        active_grants,
        "experiment.result_decisions",
    )?;
    let work_per_grant = resources
        .visits
        .iter()
        .filter(|cell| cell.loading > 0)
        .try_fold(0_usize, |sum, cell| {
            sum.checked_add(crate::signal_processing::max_log_work(cell.loading))
        })
        .and_then(|work| work.checked_mul(us.grant().frames))
        .ok_or_else(|| limit("experiment.demapper_work"))?;
    let work_window = grant_window(
        work_per_grant,
        MAX_DEMAPPER_WORK,
        active_grants,
        "experiment.demapper_work",
    )?;
    let window = sample_window.min(decision_window).min(work_window);
    let retained_grants = if grants <= window {
        grants
    } else {
        window.min(STREAMED_GRANT_DETAILS)
    };
    let capacity = total(plan.source_bits)?;
    let source_bits = requested_bits.unwrap_or(capacity);
    let frames = if plan.transmit { scheduled_frames } else { 0 };
    let symbols = frames
        .checked_mul(us.waveform().frame_symbols())
        .ok_or_else(|| limit("experiment.schedule_extent"))?;
    let codewords = total(plan.codewords.len())?;
    let coding_padding = total(plan.information_fill_bits)?;
    // The same physical positions bound emitted overhead and actual decoder decision changes.
    total(plan.capacity_bits)?;
    // The nanosecond numerator can exceed u64 even when the final duration fits.
    let duration_ns = sample_duration_ns(samples)?;
    Ok(ExperimentPreview {
        execution: ExecutionPlan {
            policy: options.execution_policy,
            capacity_bits: capacity as u64,
            symbols: Some(symbols as u64),
            frames: Some(frames as u64),
            grants: Some(grants as u64),
            codewords: codewords as u64,
            duration_ns: Some(duration_ns),
            coding_padding_bits: Some(coding_padding as u64),
            transport_padding_bits: Some((capacity - source_bits) as u64),
        },
        scheduled_samples: samples,
        received_samples: received,
        source_bits,
        codewords,
        retained_grants,
        profile_ids: us.profiles().iter().map(|profile| profile.id()).collect(),
        grant_plan: plan,
    })
}

impl RetainedPayload for ExperimentConfig {
    /// Visits all owned children, including spare capacity and private caches.
    ///
    /// # Returns
    /// Checked additional payload/entry/shared-root quantities; no cloning or science.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            us_configuration,
            source_seed,
            pre_eq,
            pre_eq_updates,
            rxmer,
            receiver,
            channel,
            guards,
        } = self;
        sum([
            us_configuration.retained_children(),
            source_seed.retained_children(),
            pre_eq.retained_children(),
            pre_eq_updates.retained_children(),
            rxmer.retained_children(),
            receiver.retained_children(),
            channel.retained_children(),
            guards.retained_children(),
        ])
    }
}

impl RetainedPayload for ExperimentOptions {
    /// Visits all owned children, including spare capacity and private caches.
    ///
    /// # Returns
    /// Checked additional payload/entry/shared-root quantities; no cloning or science.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            execution_policy,
            grants,
            maximum_samples,
            chunk_samples,
            timeout_ms,
            retained_points,
            retained_taps,
        } = self;
        sum([
            execution_policy.retained_children(),
            grants.retained_children(),
            maximum_samples.retained_children(),
            chunk_samples.retained_children(),
            timeout_ms.retained_children(),
            retained_points.retained_children(),
            retained_taps.retained_children(),
        ])
    }
}

impl RetainedPayload for ExperimentPreview {
    /// Visits all owned children, including spare capacity and private caches.
    ///
    /// # Returns
    /// Checked additional payload/entry/shared-root quantities; no cloning or science.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            execution,
            grant_plan,
            scheduled_samples,
            received_samples,
            source_bits,
            codewords,
            retained_grants,
            profile_ids,
        } = self;
        sum([
            execution.retained_children(),
            grant_plan.retained_children(),
            scheduled_samples.retained_children(),
            received_samples.retained_children(),
            source_bits.retained_children(),
            codewords.retained_children(),
            retained_grants.retained_children(),
            profile_ids.retained_children(),
        ])
    }
}

impl ExperimentConfig {
    /// Normalizes only owned report-snapshot capacities without changing values.
    ///
    /// # Returns
    /// Unit; exact boxed-slice conversion preserves order and every scientific value.
    pub(crate) fn compact_report_payload(&mut self) {
        let Self {
            us_configuration,
            source_seed: _,
            pre_eq,
            pre_eq_updates,
            rxmer,
            receiver: _,
            channel,
            guards: _,
        } = self;
        us_configuration.compact_report_payload();
        pre_eq.compact_report_payload();
        if let Some(playback) = pre_eq_updates {
            playback.compact_report_payload();
        }
        if let Some(playback) = rxmer {
            playback.compact_report_payload();
        }
        let crate::channel::ChannelConfig {
            taps,
            noise_variance: _,
            noise_seed: _,
            delay_samples: _,
            phase_radians: _,
            frequency_offset_hz: _,
        } = channel;
        *taps = std::mem::take(taps).into_boxed_slice().into_vec();
    }
}
