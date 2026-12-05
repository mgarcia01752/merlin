/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Portable spectrum acquisition settings and window calibration contracts.
use crate::DspError;
use serde::{Deserialize, Serialize};

/// Operator-selected resolution bandwidths in hertz.
pub const RBW_PRESETS_HZ: [crate::types::rf::ResolutionBandwidthHz; 3] = [30_000, 60_000, 120_000];
pub const DEFAULT_RBW_HZ: crate::types::rf::ResolutionBandwidthHz = RBW_PRESETS_HZ[0];
/// Kaiser shape range covered by the fixed analysis-grid and Bessel bounds.
pub const MAX_KAISER_BETA: f64 = 32.0;
/// Conventional Kaiser default used by both workbenches.
pub const DEFAULT_KAISER_BETA: f64 = 8.6;

/// Stable serialized acquisition windows. The enum owns every wire value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SpectrumWindow {
    #[default]
    Hann,
    Hamming,
    Blackman,
    Rectangular,
    BlackmanHarris,
    FlatTop,
    Nuttall,
    Kaiser,
}

impl SpectrumWindow {
    pub const ALL: [Self; 8] = [
        Self::Hann,
        Self::Hamming,
        Self::Blackman,
        Self::Rectangular,
        Self::BlackmanHarris,
        Self::FlatTop,
        Self::Nuttall,
        Self::Kaiser,
    ];

    /// Returns the operator-facing name of the acquisition window.
    pub fn name(self) -> &'static str {
        match self {
            Self::Hann => "Hann",
            Self::Hamming => "Hamming",
            Self::Blackman => "Blackman",
            Self::Rectangular => "Rectangular",
            Self::BlackmanHarris => "Blackman-Harris",
            Self::FlatTop => "Flat Top",
            Self::Nuttall => "Nuttall",
            Self::Kaiser => "Kaiser",
        }
    }
    // Positive magnitudes in a periodic alternating-sign cosine sum.
    pub(super) fn coefficients(self) -> &'static [f64] {
        match self {
            Self::Hann => &[0.5, 0.5],
            Self::Hamming => &[0.54, 0.46],
            Self::Blackman => &[0.42, 0.5, 0.08],
            Self::Rectangular => &[1.0],
            Self::BlackmanHarris => &[0.35875, 0.48829, 0.14128, 0.01168],
            Self::FlatTop => &[
                0.21557895,
                0.41663158,
                0.277263158,
                0.083578947,
                0.006947368,
            ],
            // Nuttall's minimum four-term Blackman-Harris variant (Nuttall4c).
            Self::Nuttall => &[0.3635819, 0.4891775, 0.1365995, 0.0106411],
            Self::Kaiser => &[],
        }
    }
}

/// Parameters applicable to a Kaiser acquisition.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowParameters {
    pub beta: f64,
}

const fn default_rbw() -> crate::types::rf::ResolutionBandwidthHz {
    DEFAULT_RBW_HZ
}

/// A directional project's accepted analysis configuration.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "WireSettings")]
pub struct SpectrumSettings {
    #[serde(skip_serializing_if = "is_default_rbw")]
    pub rbw_hz: crate::types::rf::ResolutionBandwidthHz,
    #[serde(default)]
    pub window: SpectrumWindow,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_parameters: Option<WindowParameters>,
}

fn is_default_rbw(value: &crate::types::rf::ResolutionBandwidthHz) -> bool {
    *value == DEFAULT_RBW_HZ
}

/// Reads the selected FFT window, optional parameters and requested bandwidth from JSON.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireSettings {
    #[serde(default = "default_rbw")]
    rbw_hz: crate::types::rf::ResolutionBandwidthHz,
    #[serde(default)]
    window: SpectrumWindow,
    window_parameters: Option<WindowParameters>,
}
impl TryFrom<WireSettings> for SpectrumSettings {
    /// A static diagnostic explaining an invalid spectrum setting.
    type Error = &'static str;
    fn try_from(wire: WireSettings) -> Result<Self, Self::Error> {
        Self {
            rbw_hz: wire.rbw_hz,
            window: wire.window,
            window_parameters: wire.window_parameters,
        }
        .validated()
        .map_err(|_| "Unsupported RBW or window parameters. Only Kaiser accepts beta in 0..=32.")
    }
}

impl SpectrumSettings {
    /// Whether this project uses the legacy acquisition defaults.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
    /// Rejects unsupported bandwidths, cross-window parameters and invalid beta.
    /// # Returns
    /// Accepted settings, with the Kaiser default made explicit.
    /// # Errors
    /// Values outside the finite analysis contract return InvalidSamples.
    pub fn validated(mut self) -> Result<Self, DspError> {
        if !RBW_PRESETS_HZ.contains(&self.rbw_hz) {
            return Err(DspError::InvalidSamples);
        }
        match (self.window, self.window_parameters) {
            (SpectrumWindow::Kaiser, None) => {
                self.window_parameters = Some(WindowParameters {
                    beta: DEFAULT_KAISER_BETA,
                })
            }
            (SpectrumWindow::Kaiser, Some(p)) if (0.0..=MAX_KAISER_BETA).contains(&p.beta) => (),
            (_, Some(_)) => return Err(DspError::InvalidSamples),
            _ => (),
        }
        Ok(self)
    }
}
impl Default for SpectrumSettings {
    fn default() -> Self {
        Self::from(DEFAULT_RBW_HZ)
    }
}
impl From<u32> for SpectrumSettings {
    fn from(rbw_hz: crate::types::rf::ResolutionBandwidthHz) -> Self {
        Self {
            rbw_hz,
            window: SpectrumWindow::Hann,
            window_parameters: None,
        }
    }
}

/// Measured properties of the actual unpadded segment. FFT padding only affects bin spacing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct WindowCalibration {
    pub coherent_gain: f64,
    pub window_power_gain: f64,
    pub enbw_bins: f64,
    pub effective_noise_bandwidth_hz: f64,
    pub amplitude_correction_factor: f64,
    pub power_normalization_factor: f64,
    pub fft_bin_spacing_hz: f64,
    pub unpadded_bin_spacing_hz: f64,
}

/// Corrected representations of a two-sided complex-baseband PSD bin.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct SpectralLevels {
    pub density_per_hz: f64,
    pub tone_amplitude: f64,
    pub tone_power: f64,
    pub integrated_bin_power: f64,
}
impl WindowCalibration {
    /// Derives calibration from the same periodic coefficients used by both analyzers.
    /// # Arguments
    /// * `sample_rate_hz`, `settings` - Acquisition clock and validated directional settings.
    /// # Returns
    /// Actual segment and FFT grid calibration.
    /// # Errors
    /// Rejects invalid shapes, unsupported bandwidths and sample clocks outside the bounded FFT.
    pub fn for_acquisition(
        sample_rate_hz: crate::types::rf::SampleRateHz,
        settings: SpectrumSettings,
    ) -> Result<Self, DspError> {
        Ok(super::SpectrumPlan::new(sample_rate_hz, settings)?.calibration)
    }

    /// Converts linear PSD into coherent tone levels and additive bin power.
    /// # Arguments
    /// * `density` - Linear sample-units squared per hertz (or calibrated voltage density).
    /// # Returns
    /// Corrected levels for a bin-centered complex sinusoid; additive bin power for noise integration.
    /// # Errors
    /// Undefined, negative or overflowing powers cannot be reported.
    pub fn levels(&self, density: f64) -> Result<SpectralLevels, DspError> {
        let tone_power = density * self.effective_noise_bandwidth_hz;
        let integrated_bin_power = density * self.fft_bin_spacing_hz;
        if density < 0.0 || !tone_power.is_finite() || !integrated_bin_power.is_finite() {
            return Err(DspError::InvalidSamples);
        }
        Ok(SpectralLevels {
            density_per_hz: density,
            tone_amplitude: tone_power.sqrt(),
            tone_power,
            integrated_bin_power,
        })
    }
}
