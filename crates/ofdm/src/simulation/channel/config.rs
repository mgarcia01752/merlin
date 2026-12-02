/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Frozen per-run scientific geometry and bounded duration policy.
use crate::{
    common::constants::DEFAULT_CONTINUOUS_PRBS15_SEED,
    error::invalid,
    signal_processing::waveform::samples::MAX_BLOCK_SAMPLES,
    simulation::source::{Prbs15, PrbsSeed},
    transmission::{
        layout::{CarrierLayout, CarrierLayoutSettings},
        packing::NcpModulation,
        DurationTiming, TransmissionSettings,
    },
    SimulationError,
};
use merlin_api::{retention_support::RetainedPayload, RetainedFootprint};
use std::time::Duration;
/// Application work bound, not a DOCSIS transmission-duration limit.
pub const MAX_CHANNEL_DURATION_SECONDS: u64 = 3600;
pub(crate) const PLANNING_CANCELLED: &str = "Downstream execution planning cancelled or timed out.";
/// Payload/control receiver work limit, matching the current codec admission policy.
pub const MAX_CHANNEL_DECODER_ITERATIONS: usize = 100;
/// Supply enough queued words for the maximum fixed256-QAM physical domain.
pub(crate) const QUEUED_PAYLOAD_TARGET: usize = 8;
pub(crate) const MAX_ACQUISITION_SYMBOLS: u64 = 8 * crate::types::PLC_FRAME_SYMBOLS;
pub(crate) const MAX_COMPLETION_SYMBOLS: u64 = 4096;
/// Exact schedule calculated against one immutable set of validated settings.
#[derive(Clone, Copy)]
pub(crate) struct ChannelSchedule {
    pub(crate) timing: DurationTiming,
    // Allocation-driven raw runs never pay the optional preview cost.
    #[cfg(feature = "high-level-api")]
    pub(crate) payload_plan: Option<merlin_api::ExecutionPlan>,
}

/// Independent settings snapshot; callers may edit it before creating a session.
#[derive(Clone, serde::Serialize)]
pub struct ChannelRunSettings {
    #[serde(
        default,
        skip_serializing_if = "merlin_api::ExecutionPolicy::is_allocation"
    )]
    pub execution_policy: merlin_api::ExecutionPolicy,
    pub source: crate::simulation::source::PayloadSourceConfig,
    pub data_bit_loading: Option<Vec<u8>>,
    pub impairment_timeline: Vec<super::timeline::ImpairmentEpoch>,
    /// Optional explicit RxMER power playback; mutually exclusive with epoch timelines.
    pub playback: Option<super::measurement_playback::PlaybackConfiguration>,
    pub protected_constellation: Option<super::protected_constellation::ProtectedCaptureSelection>,
    pub receiver_mode: crate::signal_processing::receiver::channel_estimation::ReceiverMode,
    /// Explicit static waveform channel; defaults to the legacy diagonal model.
    #[serde(default)]
    pub channel_filter: crate::signal_processing::channel::filter::ChannelFilterSettings,
    /// Received-only MCE reliability policy; inactive unless MCE is selected.
    #[serde(default)]
    pub mce: crate::signal_processing::receiver::channel_estimation::MceSettings,
    /// Optional bounded payload-only raw/corrected constellation observations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub constellation: Option<super::constellation::ConstellationSelection>,
    /// Exclusive injected residual source and optional supplied relative response H.
    pub impairments: crate::signal_processing::channel::impairments::ChannelImpairments,
    pub transmission: TransmissionSettings,
    pub layout: CarrierLayoutSettings,
    /// Source observation interval; acquisition, completion and drain are additional.
    pub duration: Duration,
    pub ncp_modulation: NcpModulation,
    pub prbs_seed: PrbsSeed,
    /// Positive finite noiseless demapper reference variance. Actual noise modes
    /// supply their own per-bin residual variances without changing this fallback.
    pub llr_variance: f64,
    pub max_iterations: usize,
    /// Maximum samples passed to one RX call; independent of observation duration.
    pub receive_block_samples: usize,
}
impl ChannelRunSettings {
    /// Selects the initial one-second PRBS15/QPSK-control experiment policy.
    ///
    /// # Arguments
    /// * `transmission` - Fixed numerology, frozen by session construction.
    /// * `layout` - Explicit protected roles/pilot positions; no implicit pilot synthesis.
    /// # Returns
    /// Editable settings; validation occurs before any session processing.
    pub fn new(transmission: TransmissionSettings, layout: CarrierLayoutSettings) -> Self {
        Self {
            execution_policy: Default::default(),
            source: Default::default(),
            data_bit_loading: None,
            impairment_timeline: Vec::new(),
            playback: None,
            receiver_mode: Default::default(),
            channel_filter: Default::default(),
            mce: Default::default(),
            protected_constellation: None,
            constellation: None,
            impairments: Default::default(),
            transmission,
            layout,
            duration: Duration::from_secs(1),
            ncp_modulation: NcpModulation::Qpsk,
            prbs_seed: DEFAULT_CONTINUOUS_PRBS15_SEED,
            llr_variance: 0.01,
            max_iterations: 50,
            receive_block_samples: 4096,
        }
    }
    /// Validates duration, geometry, source and receiver work limits.
    ///
    /// # Returns
    /// Integer source-observation schedule, with unused ticks explicit.
    /// # Errors
    /// Rejects invalid settings, less than one symbol, duration above one hour,
    /// invalid PRBS seed/LLRs/iterations or unsupported sample block sizes.
    pub fn validate(&self) -> Result<DurationTiming, SimulationError> {
        Ok(self
            .admit_until(Duration::from_secs(MAX_CHANNEL_DURATION_SECONDS), &|| false)?
            .timing)
    }

    /// Admits exact source timing and the already-computed finite placement together.
    /// # Arguments
    /// * `limit` - Maximum modeled payload time for this owner.
    /// * `stop` - Cancellation or host deadline checked during physical placement.
    /// # Returns
    /// Source timing, plus the finite payload receipt where one was requested.
    /// # Errors
    /// Preserves scientific validation, resource limits and cooperative cancellation.
    pub(crate) fn admit_until(
        &self,
        limit: Duration,
        stop: &impl Fn() -> bool,
    ) -> Result<ChannelSchedule, SimulationError> {
        self.mce.validate()?;
        self.channel_filter.validate()?;
        if matches!(
            self.channel_filter,
            crate::signal_processing::channel::filter::ChannelFilterSettings::CapturedFir { .. }
        ) && self.impairments.response.is_none()
        {
            return Err(SimulationError::new(
                "ChannelFilterInvalid",
                "Import a DS channel response before selecting captured FIR.",
            ));
        }
        if !matches!(
            self.channel_filter,
            crate::signal_processing::channel::filter::ChannelFilterSettings::Diagonal
        ) && !self.impairment_timeline.is_empty()
        {
            return Err(invalid("Continuous filters require a static channel response; measurement epochs are not supported."));
        }
        if self.duration > Duration::from_secs(MAX_CHANNEL_DURATION_SECONDS)
            || !self.llr_variance.is_finite()
            || self.llr_variance <= 0.0
            || !(1..=MAX_CHANNEL_DECODER_ITERATIONS).contains(&self.max_iterations)
            || !(1..=MAX_BLOCK_SAMPLES).contains(&self.receive_block_samples)
        {
            return Err(invalid("Invalid channel duration or receiver work limits."));
        }
        self.meaningful_target()?;
        let payload_plan = match self.execution_policy {
            merlin_api::ExecutionPolicy::Allocation => None,
            merlin_api::ExecutionPolicy::Payload { .. } => Some(self.plan_until(limit, stop)?),
        };
        let observation_duration = payload_plan.map_or(self.duration, |plan| {
            Duration::from_nanos(
                plan.duration_ns
                    .expect("downstream has sample-clock timing"),
            )
        });
        let timing = self.transmission.duration_timing(observation_duration)?;
        if matches!(
            self.source,
            crate::simulation::source::PayloadSourceConfig::Prbs15
        ) {
            Prbs15::new(self.prbs_seed)?;
        }
        if let Some(selection) = &self.protected_constellation {
            selection.validate()?;
        }
        let layout = CarrierLayout::new(&self.transmission, &self.layout)?;
        if let Some(physical) = &self.data_bit_loading {
            let loading =
                crate::transmission::layout::bit_loading::source_bit_loading(&layout, physical)?;
            crate::signal_processing::modulation::interleaving::mixed::PayloadBitOrder::new(
                &loading,
            )?;
        }
        if let Some(selection) = &self.constellation {
            selection.validate(&layout)?;
        }
        crate::signal_processing::channel::composition::prepare_channel(
            &self.transmission,
            &layout,
            &self.impairments,
            self.llr_variance,
            &self.channel_filter,
        )?;
        if let Some(playback) = &self.playback {
            if !self.impairment_timeline.is_empty() {
                return Err(invalid("Choose playback or measurement epochs, not both."));
            }
            let plan = playback.prepare(&self.transmission)?;
            if plan.span().0 >= timing.complete_symbols && plan.span().0 != 0 {
                return Err(SimulationError::new(
                    "PlaybackObservationTooShort",
                    "Playback final transition exceeds the observation window.",
                ));
            }
            let expected =
                super::measurement::captured_layout(&playback.profile, &self.transmission)?;
            if expected != self.layout {
                return Err(invalid(
                    "Playback layout differs from the frozen channel layout.",
                ));
            }
            match &self.impairments.noise {
                crate::signal_processing::channel::impairments::NoiseModel::Rxmer { frame }
                    if frame.key == playback.profile.key => {}
                _ => {
                    return Err(invalid(
                        "Playback requires the same RxMER identity and one noise stream.",
                    ))
                }
            }
        }
        let retained_samples = self
            .impairment_timeline
            .iter()
            .try_fold(0usize, |total, epoch| {
                let count = match &epoch.impairments.noise {
                    crate::signal_processing::channel::impairments::NoiseModel::Rxmer { frame } => {
                        frame.mer_db.len()
                    }
                    _ => 0,
                };
                total.checked_add(count)?.checked_add(
                    epoch
                        .impairments
                        .response
                        .as_ref()
                        .map_or(0, |frame| frame.iq.len()),
                )
            });
        if retained_samples.is_none_or(|count| count > 4_000_000) {
            return Err(invalid(
                "Measurement timeline exceeds the retained-sample budget.",
            ));
        }
        if self.impairment_timeline.len() > 4096 {
            return Err(invalid("Too many channel measurement epochs."));
        }
        let mut previous = 0;
        let mut previous_capture = None;
        for epoch in &self.impairment_timeline {
            if epoch.first_observation_symbol <= previous
                || epoch.first_observation_symbol >= timing.complete_symbols
            {
                return Err(invalid(
                    "Measurement transitions must increase within the observation window.",
                ));
            }
            if !matches!(
                self.impairments.noise,
                crate::signal_processing::channel::impairments::NoiseModel::Rxmer { .. }
            ) || !matches!(
                epoch.impairments.noise,
                crate::signal_processing::channel::impairments::NoiseModel::Rxmer { .. }
            ) || epoch.impairments.seed != self.impairments.seed
            {
                return Err(invalid(
                    "Measurement timeline requires one continuous seeded RxMER noise stream.",
                ));
            }
            let crate::signal_processing::channel::impairments::NoiseModel::Rxmer { frame: base } =
                &self.impairments.noise
            else {
                unreachable!()
            };
            let crate::signal_processing::channel::impairments::NoiseModel::Rxmer { frame: next } =
                &epoch.impairments.noise
            else {
                unreachable!()
            };
            if base.key != next.key
                || next.capture_time != epoch.capture_time
                || next.capture_time <= previous_capture.unwrap_or(base.capture_time)
            {
                return Err(invalid("Timeline identity/grid/epoch mismatch."));
            }
            epoch
                .impairments
                .plan(&self.transmission, &layout, self.llr_variance)?;
            previous = epoch.first_observation_symbol;
            previous_capture = Some(epoch.capture_time);
        }
        // Reserve representable absolute identities for bounded acquisition/completion/drain.
        timing
            .complete_symbols
            .checked_add(
                MAX_ACQUISITION_SYMBOLS
                    + MAX_COMPLETION_SYMBOLS
                    + u64::from(
                        self.transmission
                            .subcarrier_spacing
                            .max_time_interleaver_depth(),
                    ),
            )
            .and_then(|symbols| symbols.checked_mul(u64::from(timing.symbol_period_samples)))
            .and_then(|samples| samples.checked_add(u64::from(self.transmission.roll_off_samples)))
            .ok_or_else(|| invalid("Channel sample plan exceeds64-bit accounting."))?;
        Ok(ChannelSchedule {
            timing,
            #[cfg(feature = "high-level-api")]
            payload_plan,
        })
    }
}

impl RetainedPayload for ChannelRunSettings {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            execution_policy: _, // Fixed scalar policy lives in the counted settings layout.
            source,
            data_bit_loading,
            impairment_timeline,
            playback,
            protected_constellation,
            receiver_mode,
            channel_filter,
            mce,
            constellation,
            impairments,
            transmission,
            layout,
            duration,
            ncp_modulation,
            prbs_seed,
            llr_variance,
            max_iterations,
            receive_block_samples,
        } = self;
        merlin_api::retention_support::sum([
            source.retained_children(),
            data_bit_loading.retained_children(),
            impairment_timeline.retained_children(),
            playback.retained_children(),
            protected_constellation.retained_children(),
            receiver_mode.retained_children(),
            channel_filter.retained_children(),
            mce.retained_children(),
            constellation.retained_children(),
            impairments.retained_children(),
            transmission.retained_children(),
            layout.retained_children(),
            merlin_api::retention_support::fixed_children(duration),
            ncp_modulation.retained_children(),
            prbs_seed.retained_children(),
            llr_variance.retained_children(),
            max_iterations.retained_children(),
            receive_block_samples.retained_children(),
        ])
    }
}
