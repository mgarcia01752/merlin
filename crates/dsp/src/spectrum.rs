/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Windowed density measurements on a grid independent of PHY numerology.
use crate::{transform::TransformPlan, ComplexSample, DspError};
use std::f64::consts::TAU;

mod window;
pub use window::{
    SpectralLevels, SpectrumSettings, SpectrumWindow, WindowCalibration, WindowParameters,
    DEFAULT_KAISER_BETA, DEFAULT_RBW_HZ, MAX_KAISER_BETA, RBW_PRESETS_HZ,
};

/// Largest independent analysis grid covering Flat Top at 30 kHz downstream.
const MAX_ANALYSIS_FFT: usize = 32_768;
const MAX_WINDOWS: usize = 32;
// The widest admitted taper is Flat Top at 3.771 unpadded bins.
const MAX_WINDOW_WIDTH_BINS: f64 = 4.0;
// Numerical quadrature for the non-cosine Kaiser's initial length estimate.
const KAISER_PLANNING_POINTS: usize = 2048;

/// Modified Bessel I0 power series. The admitted beta bound keeps all terms finite.
fn bessel_i0(x: f64) -> f64 {
    let quarter_square = (x / 2.0).powi(2);
    let (mut term, mut sum) = (1.0, 1.0);
    const MAX_SERIES_TERMS: i32 = 96;
    for k in 1..=MAX_SERIES_TERMS {
        term *= quarter_square / f64::from(k).powi(2);
        sum += term;
        if term <= sum * f64::EPSILON {
            break;
        }
    }
    sum
}

fn coefficient(settings: SpectrumSettings, phase: f64, kaiser_normalizer: f64) -> f64 {
    if let Some(parameters) = settings.window_parameters {
        let position = 2.0 * phase - 1.0;
        return bessel_i0(parameters.beta * (1.0 - position.powi(2)).max(0.0).sqrt())
            / kaiser_normalizer;
    }
    settings
        .window
        .coefficients()
        .iter()
        .enumerate()
        .map(|(harmonic, amplitude)| {
            let sign = if harmonic % 2 == 0 { 1.0 } else { -1.0 };
            sign * amplitude * (TAU * harmonic as f64 * phase).cos()
        })
        .sum()
}

/// A bounded acquisition plan for a uniformly sampled contiguous interval.
pub struct SpectrumPlan {
    window: Vec<f64>,
    transform: TransformPlan,
    fft_len: usize,
    density_scale: f64,
    /// Achieved noise bandwidth from the actual window sums, in hertz.
    pub enbw_hz: f64,
    /// Validated request including the effective Kaiser beta.
    pub settings: SpectrumSettings,
    /// Gains and bandwidths measured from the actual segment coefficients.
    pub calibration: WindowCalibration,
}

impl SpectrumPlan {
    /// Selects the analysis segment on a stable FFT grid for this sample clock.
    /// # Arguments
    /// * `clock`, `rbw_hz` - Positive sample rate and supported bandwidth in Hz.
    /// # Returns
    /// A plan whose ENBW is independent of display-grid zero padding.
    /// # Errors
    /// Rejects unsupported settings and sample counts outside the FFT bound.
    pub fn new(clock: u32, settings: impl Into<SpectrumSettings>) -> Result<Self, DspError> {
        let settings = settings.into().validated()?;
        let normalizer = settings
            .window_parameters
            .map_or(1.0, |p| bessel_i0(p.beta));
        let weights =
            |n: usize| (0..n).map(move |i| coefficient(settings, i as f64 / n as f64, normalizer));
        let width_bins = if settings.window == SpectrumWindow::Kaiser {
            let (sum, energy) =
                weights(KAISER_PLANNING_POINTS).fold((0.0, 0.0), |(s, e), w| (s + w, e + w * w));
            KAISER_PLANNING_POINTS as f64 * energy / (sum * sum)
        } else {
            let c = settings.window.coefficients();
            1.0 + c[1..].iter().map(|a| a * a).sum::<f64>() / (2.0 * c[0] * c[0])
        };
        let length = (width_bins * f64::from(clock) / f64::from(settings.rbw_hz)).round() as usize;
        let covering_length =
            (MAX_WINDOW_WIDTH_BINS * f64::from(clock) / f64::from(DEFAULT_RBW_HZ)).ceil() as usize;
        if !(3..=MAX_ANALYSIS_FFT).contains(&length) || covering_length > MAX_ANALYSIS_FFT {
            return Err(DspError::InvalidSamples);
        }
        let fft_len = covering_length.next_power_of_two();
        let window: Vec<_> = weights(length).collect();
        let energy: f64 = window.iter().map(|weight| weight * weight).sum();
        let sum: f64 = window.iter().sum();
        let coherent_gain = sum / length as f64;
        let window_power_gain = energy / length as f64;
        let enbw_hz = f64::from(clock) * energy / sum.powi(2);
        let calibration = WindowCalibration {
            coherent_gain,
            window_power_gain,
            enbw_bins: window_power_gain / coherent_gain.powi(2),
            effective_noise_bandwidth_hz: enbw_hz,
            amplitude_correction_factor: 1.0 / coherent_gain,
            power_normalization_factor: 1.0 / window_power_gain,
            fft_bin_spacing_hz: f64::from(clock) / fft_len as f64,
            unpadded_bin_spacing_hz: f64::from(clock) / length as f64,
        };
        Ok(Self {
            settings,
            calibration,
            window,
            fft_len,
            transform: TransformPlan::from_length(fft_len),
            density_scale: fft_len as f64 / (f64::from(clock) * energy),
            enbw_hz,
        })
    }

    /// Returns the contiguous observation length required for one measurement.
    /// # Returns
    /// Sample count before FFT zero padding.
    pub fn window_samples(&self) -> usize {
        self.window.len()
    }

    /// Estimates centered linear two-sided power density with 50% overlap.
    /// # Arguments
    /// * `samples` - One contiguous, uniformly sampled recording in original units.
    /// * `get` - Reads the two Cartesian components from the caller's sample type.
    /// # Returns
    /// Mean squared sample units per Hz and the number of complete windows used.
    /// # Errors
    /// Rejects a short record or nonfinite samples or spectral power.
    pub fn estimate<T>(
        &self,
        samples: &[T],
        get: impl Fn(&T) -> ComplexSample,
    ) -> Result<(Vec<f64>, usize), DspError> {
        let length = self.window_samples();
        if samples.len() < length {
            return Err(DspError::InvalidSamples);
        }
        let hop = length / 2;
        let count = MAX_WINDOWS.min(1 + (samples.len() - length) / hop);
        let mut density = vec![0.0; self.fft_len];
        let mut input = vec![[0.0; 2]; self.fft_len];
        for segment in samples.windows(length).step_by(hop).take(count) {
            for ((output, sample), weight) in input.iter_mut().zip(segment).zip(&self.window) {
                *output = get(sample).map(|v| v * weight);
            }
            for (power, [i, q]) in density.iter_mut().zip(self.transform.forward(&input)?) {
                *power += (i * i + q * q) * (self.density_scale / count as f64);
            }
        }
        if density.iter().any(|power| !power.is_finite()) {
            return Err(DspError::NonfiniteOutput);
        }
        Ok((density, count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_clocks_match_periodic_hann_tone_peak_area_and_noise_bandwidth() {
        for (clock, default_window) in [(102_400_000, 5120), (204_800_000, 10240)] {
            for rbw in RBW_PRESETS_HZ {
                let plan = SpectrumPlan::new(clock, rbw).unwrap();
                let n = default_window * DEFAULT_RBW_HZ as usize / rbw as usize;
                assert_eq!(plan.window_samples(), n);
                assert!((plan.enbw_hz - f64::from(rbw)).abs() < 1e-7);
                let tone = vec![[1.0, 0.0]; n * 2];
                let (psd, averages) = plan.estimate(&tone, |v| *v).unwrap();
                assert_eq!(averages, 3);
                // Unity complex DC: peak PSD = 1/ENBW, integrated PSD = 1.
                assert!((psd[psd.len() / 2] * f64::from(rbw) - 1.0).abs() < 1e-11);
                assert!(
                    (psd.iter().sum::<f64>() * f64::from(clock) / psd.len() as f64 - 1.0).abs()
                        < 1e-11
                );
                assert!(plan.estimate(&tone[..n - 1], |v| *v).is_err());
            }
        }
        assert!(SpectrumPlan::new(102_400_000, 0).is_err());
    }
    #[test]
    fn window_choice_matches_independent_enbw_and_changes_the_leakage_pattern() {
        // Analytical ENBW in DFT bins from the published periodic coefficients.
        for (window, width) in [
            (SpectrumWindow::Hann, 1.5),
            (SpectrumWindow::Hamming, 1.3628257887517148),
            (SpectrumWindow::Blackman, 1.7267573696145124),
            (SpectrumWindow::Rectangular, 1.0),
        ] {
            for clock in [102_400_000, 204_800_000] {
                let plan = SpectrumPlan::new(
                    clock,
                    SpectrumSettings {
                        window,
                        window_parameters: None,
                        rbw_hz: 30_000,
                    },
                )
                .unwrap();
                let n = plan.window_samples();
                let expected = width * f64::from(clock) / n as f64;
                assert!((expected - plan.enbw_hz).abs() < 1e-6);
                let (trace, _) = plan.estimate(&vec![[1.0, 0.0]; n], |p| *p).unwrap();
                assert!((trace[trace.len() / 2] * expected - 1.0).abs() < 1e-10);
                assert!(
                    (trace.iter().sum::<f64>() * f64::from(clock) / trace.len() as f64 - 1.0).abs()
                        < 1e-10
                );
            }
        }
    }
}

#[cfg(test)]
mod window_vectors;
