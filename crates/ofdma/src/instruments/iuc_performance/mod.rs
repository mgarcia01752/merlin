/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Immutable, run-associated CMTS receiver performance at original physical carriers.
pub(crate) mod history;
mod projection;
mod store;

use super::{MatchedMer, VerificationSnapshot};
use crate::{resources::pilot_view::PilotPatternRole, simulation::RunStatus};
use serde::Serialize;
pub(crate) use store::PerformanceStore;

/// Allocation across the scheduled grant, independent of the particular symbol's pilot role.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IucAllocation {
    /// Selected data-carrying minislot, including its known and complementary pilots.
    Allocated,
    /// Selected minislot with zero configured loading.
    ZeroLoaded,
    /// Physical exclusion or fixed transform guard.
    Excluded,
    /// UCD unused band.
    Unused,
    /// Outside the selected grant allocation.
    Unallocated,
}

/// Availability of actual matched receiver MER, without a synthetic floor or finite cap.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IucMerState {
    /// Positive reference and error energy yield a finite logarithmic ratio.
    Finite,
    /// Exactly zero total error energy at nonzero reference energy.
    ZeroError,
    /// No matched eligible payload cells at this carrier.
    NoObservations,
    /// Receiver-equalized observations were disabled for this run.
    TapDisabled,
    /// Matched observations had no positive reference energy.
    NoReferenceEnergy,
    /// Multi-grant energy sum exceeded the available numerical range. Counts remain exact.
    EnergyOverflow,
}

/// Observed and configured data at one original FFT index; null RF indicates baseband-only input.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct IucCarrierPerformance {
    /// Original zero-based physical Fourier bin.
    pub carrier: usize,
    /// Original optional absolute center in hertz.
    pub frequency_hz: Option<u64>,
    /// Actual scheduled allocation throughout this burst.
    pub allocation: IucAllocation,
    /// Zero-based effective configured modulation-group index.
    pub group_index: Option<usize>,
    /// Original pilot-pattern ID.
    pub pilot_pattern: Option<crate::types::PilotPatternId>,
    /// Configured data bits per cell prior to pilot adjustments.
    pub loading: Option<merlin_dsp::types::qam::BitsPerSymbol>,
    /// Configured role at the first symbol only; known pilots never enter payload MER.
    pub role_first_symbol: PilotPatternRole,
    /// Observed matched ordinary data cell count across all grants.
    pub data_pairs: usize,
    /// Observed matched deboosted data-bearing complementary pilot count.
    pub complementary_pairs: usize,
    /// Accumulated ideal energy; absent when the multi-grant sum cannot be represented.
    pub reference_energy: Option<merlin_dsp::types::qam::SquaredIqTotal>,
    /// Accumulated equalized-minus-ideal squared error; absent when the sum cannot be represented.
    pub error_energy: Option<merlin_dsp::types::qam::SquaredIqTotal>,
    /// Actual finite receiver MER when available.
    pub mer_db: Option<merlin_dsp::types::qam::MerDecibels>,
    /// Explicit scientific availability regardless of allocation.
    pub mer_state: IucMerState,
    /// Optional configured probe-reference target in dB, distinct from measured payload MER.
    pub configured_rxmer_db: Option<f64>,
}

/// Accepted normalized-power playback identity behind the optional configured reference.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct IucRxmerReference {
    /// Configured combination: single, average, hold or interpolate.
    pub policy: &'static str,
    /// All original playback source identifiers in accepted order.
    pub source_ids: Vec<u64>,
    /// Grant-relative physical symbol used to query the admitted playback.
    pub playback_symbol: usize,
    /// Source IDs and positive linear normalized-error-power weights at this symbol.
    pub contributors: Vec<(u64, f64)>,
    /// Whether the configured target changes with the physical grant-symbol clock.
    pub time_varying: bool,
    /// Origin of the frozen playback, with measured provenance available on its parent report.
    pub provenance: &'static str,
}

/// Whole-run completed LDPC decisions; padding, PHY fill and independent source errors remain separate.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct IucFecStatistics {
    /// Number of completed decoding attempts, including nonconvergence.
    pub total_cw: usize,
    /// Valid completed decisions without changes to any nonzero transmitted LLR sign.
    pub clean_cw: usize,
    /// Valid completed decisions with at least one observed transmitted hard-decision change.
    pub ccw: usize,
    /// Completed decisions failing convergence, parity or shortening.
    pub ufec: usize,
    /// Completed decisions with a failed information-fill check, counted independently.
    pub fill_invalid_words: usize,
    /// LDPC-valid completed words with at least one independently confirmed meaningful-bit error.
    pub undetected_error_words: usize,
    /// Histogram indexed by actual iteration count, including zero and the configured limit.
    pub iterations_histogram: Vec<usize>,
    /// Arithmetic mean over completed decoding attempts only.
    pub mean_iterations: Option<f64>,
    /// Largest actual iteration count, absent without a completed decision.
    pub maximum_iterations: Option<usize>,
    /// Configured maximum iterations for this frozen receiver.
    pub iteration_limit: usize,
    /// Number of completed decisions performing exactly the configured maximum iterations.
    pub at_iteration_limit: usize,
}

/// One passive bounded projection of the transmitted IUC, including all actually observed grants.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct IucPerformanceSnapshot {
    /// Actual immutable run identifier.
    pub run_id: u64,
    /// Configuration generation captured by the run.
    pub configuration_generation: u64,
    /// IUC of the profile actually scheduled.
    pub iuc: crate::types::IntervalUsageCode,
    /// Original profile identifier independent of the IUC.
    pub profile_id: crate::types::BurstProfileId,
    /// Actual upstream channel identifier from the effective UCD, absent for typed baseband input.
    pub upstream_channel_id: Option<u8>,
    /// Physical FFT bin spacing in hertz.
    pub spacing_hz: merlin_dsp::types::rf::CarrierSpacingHz,
    /// Complete physical FFT length, including unallocated bins.
    pub fft_bins: usize,
    /// Original first bin in the returned window.
    pub first_carrier: usize,
    /// Original synthetic MAP first grant identity.
    pub first_grant_id: u64,
    /// Actually started scheduled grants, including a partial terminal grant.
    pub started_grants: usize,
    /// Normally completed grants independent of decoder outcome.
    pub completed_grants: usize,
    /// Terminal lifecycle, independent of recovery.
    pub status: RunStatus,
    /// Active runtime in milliseconds, excluding acknowledged pauses.
    pub elapsed_ms: u64,
    /// Actual samples received, including observation guards and channel drain.
    pub observed_samples: usize,
    /// Ceiling duration of the received sample count on the upstream sample clock.
    pub observation_duration_ns: u64,
    /// Reference plane/method identity for the measured carrier curve.
    pub mer_method: &'static str,
    /// Optional distinct configured playback reference and provenance.
    pub rxmer_reference: Option<IucRxmerReference>,
    /// Contiguous original physical bins including holes and unavailable measurements.
    pub carriers: Vec<IucCarrierPerformance>,
    /// Whole-run FEC outcomes independent of the selected carrier viewport.
    pub fec: IucFecStatistics,
    /// Independent comparison of actual recovered meaningful source bits.
    pub verification: VerificationSnapshot,
    /// Meaningful source bits emitted according to the native progress ledger.
    pub transmitted_source_bits: Option<u64>,
}
