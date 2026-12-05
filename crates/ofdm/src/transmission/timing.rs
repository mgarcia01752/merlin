/*
 * Copyright 2026 DOCSIS OFDM FEC Toolkit contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Integer sample-clock schedule; roll-off overlaps instead of extending cadence.
use super::{settings::SAMPLE_RATE_HZ, TransmissionSettings};
use crate::common::constants::NANOSECONDS_PER_SECOND;
use crate::{error::invalid, SimulationError};
use merlin_api::{retention_support::RetainedPayload, RetainedFootprint};
use serde::Serialize;
use std::time::Duration;

/// Complete source-symbol schedule within a caller-selected observation interval.
/// Acquisition, queue completion, cell drain and window tails are separate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DurationTiming {
    pub sample_rate_hz: merlin_dsp::types::rf::SampleRateHz,
    pub fft_samples: u32,
    pub symbol_period_samples: u32,
    pub windowed_symbol_samples: u32,
    pub observation_samples: u64,
    pub complete_symbols: u64,
    /// Sample ticks left after the last complete source symbol; not transmitted.
    pub unused_samples: u64,
}

/// Complete-symbol accounting within a one-second observation interval.
///
/// Does not include interleaver warm-up/drain or window tails. Those require the
/// actual transmitter/receiver state and must be reported separately by a runner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct TransmissionTiming {
    pub sample_rate_hz: merlin_dsp::types::rf::SampleRateHz,
    pub fft_samples: u32,
    pub symbol_period_samples: u32,
    pub windowed_symbol_samples: u32,
    pub observation_samples: u32,
    pub complete_symbols: u32,
    pub unused_samples: u32,
}

/// Computes the least whole-millisecond source window completing a selected symbol.
///
/// # Arguments
/// * `settings` - Existing validated downstream numerology; checked by the timing owner.
/// * `last_symbol_index` - Zero-based source-observation index, excluding acquisition/drain.
///
/// # Returns
/// Required whole milliseconds, which may exceed caller observation/runtime policies.
/// No source, waveform or receiver is constructed and no scientific state changes.
///
/// # Errors
/// Preserves timing validation errors and rejects arithmetic/output overflow.
#[cfg(all(feature = "simulation", feature = "pnm-input"))]
pub(crate) fn minimum_observation_milliseconds_after(
    settings: &TransmissionSettings,
    last_symbol_index: u64,
) -> Result<u64, SimulationError> {
    let timing = settings.one_second_timing()?;
    // Promote before including the selected period, so the u64::MAX index is representable.
    let required_periods = u128::from(last_symbol_index) + 1;
    let sample_milliseconds = required_periods
        .checked_mul(u128::from(timing.symbol_period_samples))
        .and_then(|samples| samples.checked_mul(crate::common::constants::MILLISECONDS_PER_SECOND))
        .ok_or_else(|| invalid("Minimum observation sample-clock arithmetic overflow."))?;
    let whole_milliseconds = sample_milliseconds.div_ceil(u128::from(timing.sample_rate_hz));
    u64::try_from(whole_milliseconds)
        .map_err(|_| invalid("Minimum observation exceeds 64-bit millisecond accounting."))
}

impl TransmissionSettings {
    /// Plans a duration using integer sample ticks and complete OFDM periods.
    ///
    /// # Arguments
    /// * `duration` - Positive observation time; fractions below one tick are floored.
    /// # Returns
    /// Checked64-bit sample/symbol accounting. Roll-off overlaps and adds no cadence.
    /// # Errors
    /// Rejects invalid numerology, less than one complete symbol or sample overflow.
    pub fn duration_timing(&self, duration: Duration) -> Result<DurationTiming, SimulationError> {
        let ticks = duration
            .as_nanos()
            .checked_mul(u128::from(SAMPLE_RATE_HZ))
            .ok_or_else(|| invalid("Observation duration multiplication overflow."))?
            / NANOSECONDS_PER_SECOND;
        let ticks = u64::try_from(ticks)
            .map_err(|_| invalid("Observation duration exceeds64-bit sample accounting."))?;
        self.sample_timing(ticks)
    }

    /// Plans an exact sample-clock observation budget without floating-point time.
    ///
    /// # Arguments
    /// * `observation_samples` - Available ticks at204.8Msamples/s, at least one period.
    /// # Returns
    /// Whole source symbols and unused trailing ticks, without warm-up/drain.
    /// # Errors
    /// Rejects invalid settings or an interval shorter than one complete symbol.
    pub fn sample_timing(
        &self,
        observation_samples: u64,
    ) -> Result<DurationTiming, SimulationError> {
        self.validate()?;
        let fft_samples = self.subcarrier_spacing.fft_samples();
        let symbol_period_samples = fft_samples + u32::from(self.cyclic_prefix_samples);
        if observation_samples < u64::from(symbol_period_samples) {
            return Err(invalid(
                "Observation must contain at least one complete OFDM symbol.",
            ));
        }
        Ok(DurationTiming {
            sample_rate_hz: SAMPLE_RATE_HZ,
            fft_samples,
            symbol_period_samples,
            windowed_symbol_samples: symbol_period_samples + u32::from(self.roll_off_samples),
            observation_samples,
            complete_symbols: observation_samples / u64::from(symbol_period_samples),
            unused_samples: observation_samples % u64::from(symbol_period_samples),
        })
    }

    /// Calculates the one-second noiseless experiment's sample-clock schedule.
    /// # Returns
    /// Whole symbols wholly inside one second, plus unused sample-clock ticks.
    /// # Errors
    /// Rejects invalid transmission settings before calculating timing.
    pub fn one_second_timing(&self) -> Result<TransmissionTiming, SimulationError> {
        let timing = self.duration_timing(Duration::from_secs(1))?;
        Ok(TransmissionTiming {
            sample_rate_hz: timing.sample_rate_hz,
            fft_samples: timing.fft_samples,
            symbol_period_samples: timing.symbol_period_samples,
            windowed_symbol_samples: timing.windowed_symbol_samples,
            observation_samples: timing.observation_samples as u32,
            complete_symbols: timing.complete_symbols as u32,
            unused_samples: timing.unused_samples as u32,
        })
    }
}

impl RetainedPayload for DurationTiming {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            sample_rate_hz,
            fft_samples,
            symbol_period_samples,
            windowed_symbol_samples,
            observation_samples,
            complete_symbols,
            unused_samples,
        } = self;
        merlin_api::retention_support::sum([
            sample_rate_hz.retained_children(),
            fft_samples.retained_children(),
            symbol_period_samples.retained_children(),
            windowed_symbol_samples.retained_children(),
            observation_samples.retained_children(),
            complete_symbols.retained_children(),
            unused_samples.retained_children(),
        ])
    }
}
