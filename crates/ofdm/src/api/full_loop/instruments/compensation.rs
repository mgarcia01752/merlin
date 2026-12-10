/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Post-run comparison at the same physical FFT bin. No receiver reads these diagnostics.
use crate::types::{
    channel_response::{PhaseDegrees, TransferError},
    IqPair, SignalTimeUs,
};
use serde::Serialize;

/// Numerical inverse floor in squared normalized complex-voltage units.
const MIN_ESTIMATE_POWER: f64 = 1e-12;

/// Error and coverage over the same active bins and one retained pilot estimate.
#[derive(Serialize)]
pub struct CompensationMetrics {
    pub active_bins: usize,
    pub valid_bins: usize,
    pub deep_null_bins: Vec<usize>,
    pub rms_complex_estimation_error: Option<TransferError>,
    pub rms_residual_magnitude_error: Option<TransferError>,
    pub rms_residual_phase_degrees: Option<PhaseDegrees>,
    pub group_delay_peak_to_peak_us: Option<SignalTimeUs>,
}
/// Relative response and error sums for bins where the diagonal inverse exists.
pub(super) fn compare(
    applied: &[Option<IqPair>],
    estimate: &[IqPair],
    spacing_hz: merlin_dsp::types::rf::CarrierSpacingHz,
) -> (Vec<Option<IqPair>>, CompensationMetrics) {
    let mut metrics = CompensationMetrics {
        active_bins: 0,
        valid_bins: 0,
        deep_null_bins: Vec::new(),
        rms_complex_estimation_error: None,
        rms_residual_magnitude_error: None,
        rms_residual_phase_degrees: None,
        group_delay_peak_to_peak_us: None,
    };
    let mut complex_error_energy = 0.0;
    let mut magnitude_error_energy = 0.0;
    let mut phase_error_energy = 0.0;
    let mut residual = vec![None; applied.len()];
    for (index, (applied, estimate)) in applied.iter().zip(estimate).enumerate() {
        let Some(channel) = applied else { continue };
        metrics.active_bins += 1;
        let [real, imaginary] = *estimate;
        let power = real * real + imaginary * imaginary;
        if !power.is_finite() || power < MIN_ESTIMATE_POWER {
            metrics.deep_null_bins.push(index);
            continue;
        }
        let ratio = [
            (channel[0] * real + channel[1] * imaginary) / power,
            (channel[1] * real - channel[0] * imaginary) / power,
        ];
        if ratio.iter().all(|component| component.is_finite()) {
            residual[index] = Some(ratio);
            complex_error_energy += (channel[0] - real).powi(2) + (channel[1] - imaginary).powi(2);
            magnitude_error_energy += (ratio[0].hypot(ratio[1]) - 1.0).powi(2);
            phase_error_energy += ratio[1].atan2(ratio[0]).to_degrees().powi(2);
            metrics.valid_bins += 1;
        }
    }
    if metrics.valid_bins > 0 {
        let count = metrics.valid_bins as f64;
        metrics.rms_complex_estimation_error = Some((complex_error_energy / count).sqrt());
        metrics.rms_residual_magnitude_error = Some((magnitude_error_energy / count).sqrt());
        metrics.rms_residual_phase_degrees = Some((phase_error_energy / count).sqrt());
        let delay = crate::api::channel::phase_trace(&residual, spacing_hz).group_delay_us;
        let mut values = delay.iter().flatten().copied();
        if let Some(first) = values.next() {
            let (min, max) = values.fold((first, first), |(lo, hi), v| (lo.min(v), hi.max(v)));
            metrics.group_delay_peak_to_peak_us = Some(max - min);
        }
    }
    (residual, metrics)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phased_ratio_and_missing_coverage_are_independent() {
        let (r, m) = compare(
            &[Some([0.0, 2.0]), None, Some([0.0, 1.0]), Some([1.0, 0.0])],
            &[[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1e-9, 0.0]],
            50_000,
        );
        assert_eq!(r, [Some([0.0, 2.0]), None, Some([1.0, 0.0]), None]);
        assert_eq!((m.active_bins, m.valid_bins), (3, 2));
        assert_eq!(m.deep_null_bins, [3]);
        assert_eq!(m.rms_residual_magnitude_error, Some(0.5f64.sqrt()));
        assert_eq!(m.group_delay_peak_to_peak_us, None);
    }
}
