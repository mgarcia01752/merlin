/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Electrical units for actual idle TX PSD; no channel simulation or gain is applied.
use super::*;
use crate::{signal_processing::channel::spectrum, transmission::layout::CarrierLayout};

impl TransmitterPreview {
    /// Calibrates actual retained idle TX PSD using an explicit accepted electrical reference.
    /// # Arguments
    /// * `channel` - Immutable settings supplying calibration only; gain/noise are not applied.
    /// * `start`, `count` - Original FFT-bin viewport; zero count selects the remaining span.
    /// # Returns
    /// Owned unit-labelled PSD and full occupied-band power before the amplifier.
    /// No transmitter/channel state advances, and zoom does not change integrated power.
    /// # Errors
    /// Preserves malformed original geometry, viewport, finite density and calibration failures.
    pub fn calibrated_spectrum(
        &self,
        channel: &ChannelConfiguration,
        start: usize,
        count: usize,
    ) -> ApiResult<ChannelSpectrum> {
        let layout = CarrierLayout::new(&self.inner.settings, &self.inner.layout)?;
        Ok(spectrum::view(
            &self.inner.spectrum,
            &layout,
            &channel.settings().power,
            "tx_post_overlap_before_channel",
            start,
            count,
        )?)
    }
    /// Reanalyzes the retained idle TX samples using the selected analysis window.
    /// # Arguments
    /// * `channel`, `rbw_hz` - Electrical reference and requested ENBW in Hz.
    /// * `start`, `count` - Independent analysis-bin viewport (zero count for full span).
    /// # Returns
    /// Calibrated PSD and achieved RBW without rerunning transmission.
    /// # Errors
    /// Rejects unsupported RBW, short history and invalid viewports.
    pub fn windowed_spectrum(
        &self,
        channel: &ChannelConfiguration,
        rbw_hz: impl Into<crate::api::SpectrumSettings>,
        start: usize,
        count: usize,
    ) -> ApiResult<ChannelSpectrum> {
        use crate::signal_processing::waveform::spectrum::{analysis_plan, estimate_windowed};
        let settings = rbw_hz.into();
        let plan = analysis_plan(settings)?;
        let estimate = estimate_windowed(
            &plan,
            self.inner.layout.zero_frequency_hz,
            &self.inner.samples,
        )?;
        let layout = CarrierLayout::new(&self.inner.settings, &self.inner.layout)?;
        let mut view = spectrum::view(
            &estimate,
            &layout,
            &channel.settings().power,
            "tx_post_overlap_before_channel",
            start,
            count,
        )?;
        view.acquisition = Some(spectrum::WindowAcquisition {
            settings: plan.settings,
            calibration: plan.calibration,
            window: settings.window.name(),
            window_samples: plan.window_samples(),
            requested_rbw_hz: settings.rbw_hz,
        });
        Ok(view)
    }
}
