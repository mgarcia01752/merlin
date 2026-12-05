/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Per-carrier post-equalization MER against an independent diagnostic reference.
use merlin_api::{retention_support::RetainedPayload, RetainedFootprint};
use merlin_dsp::types::qam::{
    AccumulatedPairCount, IqPair, MerDecibels, SquaredIqTotal, SumOfSquaredIqError,
    SumOfSquaredReferenceIq,
};
use serde::Serialize;
/// Constant-space power sums for one physical FFT bin during source observation.
/// The reference is diagnostic TX truth, never a decoder input or slicer decision.
#[derive(Debug, Default, Clone, PartialEq, Serialize)]
pub struct CarrierMer {
    samples: AccumulatedPairCount,
    signal_power: SumOfSquaredReferenceIq,
    error_power: SumOfSquaredIqError,
}
impl CarrierMer {
    /// Records one matched reference/received cell after equalization.
    /// # Arguments
    /// * `reference`, `received` - Finite complex I/Q values on the same physical bin.
    /// # Returns
    /// Unit; invalid pairs are ignored, leaving their gap unmeasured.
    pub fn observe(&mut self, reference: IqPair, received: IqPair) {
        if reference.iter().chain(&received).any(|v| !v.is_finite()) {
            return;
        }
        let signal = self.signal_power.including(reference);
        let error = self.error_power.including(received, reference);
        if !signal.total().is_finite() || !error.total().is_finite() || self.samples == u64::MAX {
            return;
        }
        self.signal_power = signal;
        self.error_power = error;
        self.samples += 1;
    }
    /// Reads the number of valid same-bin reference/received comparisons.
    /// # Returns
    /// Zero denotes an unmeasured bin, never zero MER.
    pub fn samples(&self) -> AccumulatedPairCount {
        self.samples
    }
    /// Calculates the power-ratio MER without averaging logarithmic dB values.
    /// # Returns
    /// Finite dB, or None for missing/zero-signal or exact zero-error observations.
    /// Zero-error bins remain distinguishable via samples and error_power getters.
    pub fn mer_db(&self) -> Option<MerDecibels> {
        if self.signal_power.total() > 0.0 && self.error_power.total() > 0.0 {
            let value = merlin_dsp::common::constants::POWER_RATIO_DECIBEL_FACTOR
                * (self.signal_power.total().log10() - self.error_power.total().log10());
            value.is_finite().then_some(value)
        } else {
            None
        }
    }
    /// Reads accumulated reference power in the diagnostic normalization.
    /// # Returns
    /// Linear power sum over samples, not a calibrated RF measurement.
    pub fn signal_power(&self) -> SquaredIqTotal {
        self.signal_power.total()
    }
    /// Reads accumulated squared complex-error power.
    /// # Returns
    /// Linear error-power sum over samples; zero with samples denotes exact agreement.
    pub fn error_power(&self) -> SquaredIqTotal {
        self.error_power.total()
    }
}

impl RetainedPayload for CarrierMer {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            samples,
            signal_power,
            error_power,
        } = self;
        merlin_api::retention_support::sum([
            samples.retained_children(),
            signal_power.total().retained_children(),
            error_power.total().retained_children(),
        ])
    }
}
