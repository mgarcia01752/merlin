/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Cooperative bounded job lifecycle around the independent channel stepper.
use super::{ChannelRun, ChannelRunSettings, ChannelSummary, ChannelWordResult};
use crate::{
    error::invalid,
    simulation::test_points::{ProbeObserver, ProbeStats, TestPointProbe},
    SimulationError,
};
use merlin_api::Cancellation;
use merlin_api::{retention_support::RetainedPayload, RetainedFootprint};
use serde::{Deserialize, Serialize};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};
/// Raw callers need full admission. Prepared owners supply the exact immutable source clock.
#[derive(Clone, Copy)]
pub(crate) enum JobInput<'a> {
    Raw(&'a ChannelRunSettings),
    #[cfg(feature = "high-level-api")]
    Prepared(&'a ChannelRunSettings, crate::transmission::DurationTiming),
}
impl JobInput<'_> {
    fn start(&self) -> Result<ChannelRun, SimulationError> {
        match self {
            Self::Raw(settings) => ChannelRun::new(settings),
            #[cfg(feature = "high-level-api")]
            Self::Prepared(settings, timing) => ChannelRun::from_timing(settings, *timing),
        }
    }
    fn settings(&self) -> &ChannelRunSettings {
        match self {
            Self::Raw(settings) => settings,
            #[cfg(feature = "high-level-api")]
            Self::Prepared(settings, _) => settings,
        }
    }
}
/// Maximum retained detailed comparisons; scalar scientific totals always continue.
pub const MAX_RETAINED_WORDS: usize = 10_000;
/// Application host-runtime ceiling, checked between bounded OFDM steps.
pub const MAX_JOB_RUNTIME_MS: u64 = 300_000;
/// Work/output policy independent of the simulated observation duration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ChannelJobLimits {
    pub max_runtime_ms: u64,
    pub max_retained_words: usize,
}
impl Default for ChannelJobLimits {
    /// Selects a five-minute host budget and64 retained detailed word comparisons.
    /// # Returns
    /// Finite defaults; simulation time remains a separate channel setting.
    fn default() -> Self {
        Self {
            max_runtime_ms: MAX_JOB_RUNTIME_MS,
            max_retained_words: 64,
        }
    }
}
impl ChannelJobLimits {
    /// Checks finite host-work and retained-detail policy before opening outputs.
    /// # Returns
    /// Unit for a supported runtime and memory budget; zero retained words is valid.
    /// # Errors
    /// Rejects zero/excess runtime or more than MAX_RETAINED_WORDS details.
    pub fn validate(&self) -> Result<(), SimulationError> {
        if !(1..=MAX_JOB_RUNTIME_MS).contains(&self.max_runtime_ms)
            || self.max_retained_words > MAX_RETAINED_WORDS
        {
            return Err(invalid("Invalid channel runtime or retained-word budget."));
        }
        Ok(())
    }
}
/// Job completion status, separate from scientific BER and stepper phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelJobStatus {
    Complete,
    Cancelled,
    RuntimeExceeded,
    Failed,
}
/// Small notification; callback latency counts toward the host-runtime budget.
#[derive(Debug, Clone, Serialize)]
pub struct ChannelProgress {
    /// Actual execution counts at this completed native step.
    pub execution: merlin_api::ExecutionProgress,
    /// Received-only MCE training/tracking state; absent for reference modes.
    pub receiver_reliability:
        Option<crate::signal_processing::receiver::channel_estimation::ReceiverReliability>,
    pub phase: super::ChannelPhase,
    pub completed_source_symbols: u64,
    pub requested_source_symbols: u64,
    pub recovered_payloads: u64,
    pub elapsed_ms: u64,
}
/// Shared typed result for complete and partial runs; no calculations belong in adapters.
#[derive(Serialize)]
pub struct ChannelJobResult {
    /// Applied-channel reconstruction diagnostics, never receiver input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_filter: Option<crate::signal_processing::channel::filter::FilterDiagnostics>,
    /// Receiver-only noise/status summary; absent when MCE is disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_reliability:
        Option<crate::signal_processing::receiver::channel_estimation::ReceiverReliability>,
    /// Observation-only post-equalization MER indexed by physical FFT bin.
    pub carrier_mer: Vec<super::performance::CarrierMer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovered_file: Option<crate::simulation::source::file::RecoveredFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_estimate:
        Option<crate::signal_processing::receiver::channel_estimation::ChannelEstimate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protected_constellation: Option<super::protected_constellation::ProtectedConstellation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub constellation: Option<super::constellation::ConstellationResult>,
    pub schema_version: u16,
    pub status: ChannelJobStatus,
    pub elapsed_ms: u64,
    pub settings: ChannelRunSettings,
    pub limits: ChannelJobLimits,
    pub summary: ChannelSummary,
    pub retained_words: Vec<ChannelWordResult>,
    pub omitted_word_details: u64,
    pub unrecovered_generated_payloads: u64,
    pub probe_stats: ProbeStats,
    pub error: Option<SimulationError>,
}
/// Runs the selected-source channel with cooperative cancellation and finite host/output budgets.
/// # Arguments
/// * `settings` - Frozen scientific settings; simulated time and host budget are distinct.
/// * `limits` - Runtime and detailed-word retention bounds; zero retained words is valid.
/// * `cancel` - Caller-owned token checked before every OFDM step, including acquisition/drain.
/// * `probe` - Shared finite optional observation selection.
/// * `observer` - Read-only sink; a sink failure returns a Failed result with completed totals.
/// * `progress` - Small notification after each completed step; does not receive mutable stages.
/// # Returns
/// Complete, Cancelled, RuntimeExceeded or Failed result preserving completed comparisons.
/// No comparison is fabricated for unfinished codewords. Wall time can exceed the budget
/// by one bounded step plus callback/constructor latency; calls cannot be interrupted mid-step.
/// # Errors
/// Rejects invalid settings/limits or construction failures before a job starts.
pub fn run_channel(
    settings: &ChannelRunSettings,
    limits: &ChannelJobLimits,
    cancel: &AtomicBool,
    probe: &mut TestPointProbe,
    observer: &mut impl ProbeObserver,
    progress: impl FnMut(ChannelProgress),
) -> Result<ChannelJobResult, SimulationError> {
    run_channel_controlled(
        settings,
        limits,
        cancel,
        &AtomicBool::new(false),
        probe,
        observer,
        progress,
    )
}

/// Runs one channel with cooperative pause at completed OFDM-step boundaries.
/// # Arguments
/// * `settings` - Frozen source/channel/receiver request.
/// * `limits` - Active host runtime and retained word budgets.
/// * `cancel` - Stop token, honored while paused and before each step.
/// * `paused` - Pause gate; clearing it resumes the same scientific session.
/// * `probe` - Bounded immutable observation selection.
/// * `observer` - Read-only observer, never a source of receiver truth.
/// * `progress` - Notification after each completed step.
/// # Returns
/// Complete or partial real results; paused time is excluded from host runtime.
/// # Errors
/// Reports validation/construction errors before processing starts.
#[allow(clippy::too_many_arguments)]
pub fn run_channel_controlled(
    settings: &ChannelRunSettings,
    limits: &ChannelJobLimits,
    cancel: &AtomicBool,
    paused: &AtomicBool,
    probe: &mut TestPointProbe,
    observer: &mut impl ProbeObserver,
    progress: impl FnMut(ChannelProgress),
) -> Result<ChannelJobResult, SimulationError> {
    run_controlled_with_cancellation(
        JobInput::Raw(settings),
        limits,
        cancel,
        paused,
        probe,
        observer,
        progress,
    )
}

/// Runs a public controller through the same scientific job loop.
///
/// # Arguments
/// * `input`, `limits` - Frozen scientific input and finite job budgets.
/// * `cancel` - Read-only shared stop query, checked at existing step boundaries.
/// * `probe`, `observer` - Existing bounded passive observation owners.
/// * `progress` - Existing after-step progress sink.
///
/// # Returns
/// The unchanged complete/partial channel result and retained outcomes.
///
/// # Errors
/// Propagates the same admission/construction failures as run_channel.
#[cfg(feature = "high-level-api")]
pub(crate) fn run_channel_with_cancellation(
    input: JobInput<'_>,
    limits: &ChannelJobLimits,
    cancel: &impl Cancellation,
    probe: &mut TestPointProbe,
    observer: &mut impl ProbeObserver,
    progress: impl FnMut(ChannelProgress),
) -> Result<ChannelJobResult, SimulationError> {
    run_controlled_with_cancellation(
        input,
        limits,
        cancel,
        &AtomicBool::new(false),
        probe,
        observer,
        progress,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_controlled_with_cancellation(
    input: JobInput<'_>,
    limits: &ChannelJobLimits,
    cancel: &impl Cancellation,
    paused: &AtomicBool,
    probe: &mut TestPointProbe,
    observer: &mut impl ProbeObserver,
    progress: impl FnMut(ChannelProgress),
) -> Result<ChannelJobResult, SimulationError> {
    run_notified_with_cancellation(
        input,
        limits,
        cancel,
        paused,
        probe,
        observer,
        progress,
        |_| {},
    )
}

/// Internal API bridge over the same safe-boundary pause loop; notifications observe only.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_notified_with_cancellation(
    input: JobInput<'_>,
    limits: &ChannelJobLimits,
    cancel: &impl Cancellation,
    paused: &AtomicBool,
    probe: &mut TestPointProbe,
    observer: &mut impl ProbeObserver,
    progress: impl FnMut(ChannelProgress),
    mut pause_changed: impl FnMut(bool),
) -> Result<ChannelJobResult, SimulationError> {
    let started = Instant::now();
    let pause_time = std::cell::Cell::new(std::time::Duration::ZERO);
    run_with_clock(
        input,
        limits,
        cancel,
        probe,
        observer,
        progress,
        || {
            started
                .elapsed()
                .saturating_sub(pause_time.get())
                .as_millis()
                .min(u128::from(u64::MAX)) as u64
        },
        || {
            if paused.load(Ordering::Relaxed) {
                let since = Instant::now();
                pause_changed(true);
                while paused.load(Ordering::Relaxed) && !cancel.is_cancelled() {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                pause_time.set(pause_time.get() + since.elapsed());
                pause_changed(false);
            }
        },
    )
}
#[allow(clippy::too_many_arguments)]
fn run_with_clock(
    input: JobInput<'_>,
    limits: &ChannelJobLimits,
    cancel: &impl Cancellation,
    probe: &mut TestPointProbe,
    observer: &mut impl ProbeObserver,
    mut progress: impl FnMut(ChannelProgress),
    mut elapsed: impl FnMut() -> u64,
    mut wait: impl FnMut(),
) -> Result<ChannelJobResult, SimulationError> {
    limits.validate()?;
    let mut session = input.start()?;
    let settings = input.settings();
    let mut retained_words = Vec::new();
    let mut omitted_word_details = 0;
    let mut error = None;
    let status = loop {
        wait();
        if cancel.is_cancelled() {
            break ChannelJobStatus::Cancelled;
        }
        if elapsed() >= limits.max_runtime_ms {
            break ChannelJobStatus::RuntimeExceeded;
        }
        match session.advance(probe, observer) {
            Ok(Some(step)) => {
                for word in step.recovered {
                    if retained_words.len() < limits.max_retained_words {
                        retained_words.push(word);
                    } else {
                        omitted_word_details += 1;
                    }
                }
                let summary = session.summary();
                progress(ChannelProgress {
                    execution: summary.execution,
                    receiver_reliability: session.receiver_reliability().cloned(),
                    phase: summary.phase,
                    completed_source_symbols: summary.observation_symbols,
                    requested_source_symbols: summary.timing.complete_symbols,
                    recovered_payloads: summary.recovered_payloads,
                    elapsed_ms: elapsed(),
                });
                if summary.phase == super::ChannelPhase::Finished {
                    break ChannelJobStatus::Complete;
                }
            }
            Ok(None) => break ChannelJobStatus::Complete,
            Err(failure) => {
                error = Some(failure);
                break ChannelJobStatus::Failed;
            }
        }
    };
    if status == ChannelJobStatus::RuntimeExceeded {
        log::warn!(
            "channel-runtime-exceeded completed-source-symbols={}",
            session.summary().observation_symbols
        );
    }
    // A failed observation can follow scientific recovery in the failed step. Those
    // comparisons stay in summary even though no successful step detail was returned.
    omitted_word_details = omitted_word_details.max(
        session
            .summary()
            .recovered_payloads
            .saturating_sub(retained_words.len() as u64),
    );
    let constellation = session.take_constellation();
    let protected_constellation = session.take_protected_constellation();
    Ok(ChannelJobResult {
        channel_filter: session.filter_diagnostics().cloned(),
        receiver_reliability: session.receiver_reliability().cloned(),
        carrier_mer: session.carrier_mer(),
        recovered_file: session.recovered_file(),
        channel_estimate: session.channel_estimate().cloned(),
        protected_constellation,
        constellation,
        schema_version: 1,
        status,
        elapsed_ms: elapsed(),
        settings: settings.clone(),
        limits: limits.clone(),
        summary: session.summary().clone(),
        retained_words,
        omitted_word_details,
        unrecovered_generated_payloads: session
            .summary()
            .generated_payloads
            .saturating_sub(session.summary().recovered_payloads),
        probe_stats: probe.stats(),
        error,
    })
}
impl RetainedPayload for ChannelJobLimits {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            max_runtime_ms,
            max_retained_words,
        } = self;
        merlin_api::retention_support::sum([
            max_runtime_ms.retained_children(),
            max_retained_words.retained_children(),
        ])
    }
}

impl RetainedPayload for ChannelJobResult {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            channel_filter,
            receiver_reliability,
            carrier_mer,
            recovered_file,
            channel_estimate,
            protected_constellation,
            constellation,
            schema_version,
            status,
            elapsed_ms,
            settings,
            limits,
            summary,
            retained_words,
            omitted_word_details,
            unrecovered_generated_payloads,
            probe_stats,
            error,
        } = self;
        merlin_api::retention_support::sum([
            channel_filter.retained_children(),
            receiver_reliability.retained_children(),
            carrier_mer.retained_children(),
            recovered_file.retained_children(),
            channel_estimate.retained_children(),
            protected_constellation.retained_children(),
            constellation.retained_children(),
            schema_version.retained_children(),
            status.retained_children(),
            elapsed_ms.retained_children(),
            settings.retained_children(),
            limits.retained_children(),
            summary.retained_children(),
            retained_words.retained_children(),
            omitted_word_details.retained_children(),
            unrecovered_generated_payloads.retained_children(),
            probe_stats.retained_children(),
            error.retained_children(),
        ])
    }
}

impl RetainedPayload for ChannelJobStatus {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        match self {
            Self::Complete => Some(RetainedFootprint::default()),
            Self::Cancelled => Some(RetainedFootprint::default()),
            Self::RuntimeExceeded => Some(RetainedFootprint::default()),
            Self::Failed => Some(RetainedFootprint::default()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_host_budget_returns_partial_without_fake_ber() {
        let transmission = crate::transmission::TransmissionSettings::default();
        let layout = crate::transmission::layout::CarrierLayoutSettings {
            zero_frequency_hz: 100_000_000,
            first_active_bin: 320,
            active_end_exclusive: 1280,
            plc_first_bin: 752,
            excluded_bins: vec![1200],
            additional_continuous_pilots: vec![352, 448, 544, 920, 1008, 1080, 1176, 1256],
        };
        let settings = ChannelRunSettings::new(transmission, layout);
        let result = run_with_clock(
            JobInput::Raw(&settings),
            &ChannelJobLimits {
                max_runtime_ms: 1,
                max_retained_words: 0,
            },
            &AtomicBool::new(false),
            &mut TestPointProbe::disabled(),
            &mut crate::simulation::test_points::NoopObserver,
            |_| {},
            || 2,
            || {},
        )
        .unwrap();
        assert_eq!(result.status, ChannelJobStatus::RuntimeExceeded);
        assert_eq!(result.summary.comparison.bits_tested, 0);
        assert_eq!(result.summary.payload_ber, None);
    }
}
