/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Windowed density measurements on a grid independent of PHY numerology.
use crate::{transform::TransformPlan, ComplexSample, DspError};
use std::f64::consts::TAU;

/// Supported operator-selected equivalent noise bandwidths, in hertz.
pub const RBW_PRESETS_HZ: [u32; 3] = [30_000, 60_000, 120_000];
/// Default spectrum acquisition in both workbenches.
pub const DEFAULT_RBW_HZ: u32 = RBW_PRESETS_HZ[0];
/// Longest analysis FFT at the downstream sample clock and narrowest RBW.
const MAX_ANALYSIS_FFT: usize = 16_384;
/// Cap Welch work and scratch independently of the retained recording duration.
const MAX_WINDOWS: usize = 32;

/// Periodic analysis windows, in stable Workbench selector order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpectrumWindow {
    #[default]
    Hann,
    Hamming,
    Blackman,
    Rectangular,
}

impl SpectrumWindow {
    /// Stable selector order for the common public instrument.
    pub const ALL: [Self; 4] = [Self::Hann, Self::Hamming, Self::Blackman, Self::Rectangular];

    /// Returns the window name used by native acquisition metadata and Python.
    pub fn name(self) -> &'static str {
        match self {
            Self::Hann => "Hann",
            Self::Hamming => "Hamming",
            Self::Blackman => "Blackman",
            Self::Rectangular => "Rectangular",
        }
    }

    // Standard periodic cosine series: a0 - a1*cos(t) + a2*cos(2t).
    fn coefficients(self) -> [f64; 3] {
        match self {
            Self::Hann => [0.5, 0.5, 0.0],
            Self::Hamming => [0.54, 0.46, 0.0],
            Self::Blackman => [0.42, 0.5, 0.08],
            Self::Rectangular => [1.0, 0.0, 0.0],
        }
    }
}

/// Bandwidth request for a time-domain analyzer, independent of the PHY grid.
#[derive(Clone, Copy, Debug)]
pub struct SpectrumSettings {
    pub rbw_hz: u32,
    pub window: SpectrumWindow,
}

impl From<u32> for SpectrumSettings {
    /// Selects the default Hann taper for an explicit bandwidth.
    fn from(rbw_hz: u32) -> Self {
        Self {
            rbw_hz,
            window: SpectrumWindow::Hann,
        }
    }
}

/// A bounded acquisition plan for a uniformly sampled contiguous interval.
pub struct SpectrumPlan {
    window: Vec<f64>,
    transform: TransformPlan,
    fft_len: usize,
    density_scale: f64,
    /// Achieved noise bandwidth from the actual window sums, in hertz.
    pub enbw_hz: f64,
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
        let SpectrumSettings {
            rbw_hz,
            window: taper,
        } = settings.into();
        if !RBW_PRESETS_HZ.contains(&rbw_hz) {
            return Err(DspError::InvalidSamples);
        }
        let [dc, fundamental, second] = taper.coefficients();
        // Orthogonality of the periodic harmonics gives ENBW in unpadded bins.
        let width_bins = 1.0 + (fundamental.powi(2) + second.powi(2)) / (2.0 * dc.powi(2));
        let length = (width_bins * f64::from(clock) / f64::from(rbw_hz)).round() as usize;
        if !(3..=MAX_ANALYSIS_FFT).contains(&length) {
            return Err(DspError::InvalidSamples);
        }
        // Keep zoom and cursor bin identity stable when the operator changes RBW.
        // Two bins cover our widest taper (Blackman, about 1.727 bins).
        let narrowest = (2.0 * f64::from(clock) / f64::from(RBW_PRESETS_HZ[0])).round() as usize;
        if narrowest > MAX_ANALYSIS_FFT {
            return Err(DspError::InvalidSamples);
        }
        let fft_len = narrowest.next_power_of_two();
        let window: Vec<_> = (0..length)
            .map(|index| {
                let phase = TAU * index as f64 / length as f64;
                dc - fundamental * phase.cos() + second * (2.0 * phase).cos()
            })
            .collect();
        let energy: f64 = window.iter().map(|weight| weight * weight).sum();
        let sum: f64 = window.iter().sum();
        Ok(Self {
            window,
            fft_len,
            transform: TransformPlan::from_length(fft_len),
            density_scale: fft_len as f64 / (f64::from(clock) * energy),
            enbw_hz: f64::from(clock) * energy / sum.powi(2),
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
