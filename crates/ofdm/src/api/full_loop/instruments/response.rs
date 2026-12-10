/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Configured H and actual receiver H-hat remain independent reference planes.
use super::*;
use crate::{
    signal_processing::{
        channel::composition::prepare_channel, receiver::diagnostics::response_diagnostics,
    },
    transmission::layout::{CarrierLayout, PhysicalCarrierRole},
};

/// Explicit response source; absence of H-hat never selects configured H implicitly.
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum FullLoopResponseSource {
    Configured,
    ReceiverEstimate {
        snapshot: usize,
    },
    /// Post-reception diagonal channel ratio on the selected estimate’s physical grid.
    Residual {
        snapshot: usize,
    },
}
/// Response source and explicit uniform-cable velocity factor for the diagnostic delay ruler.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FullLoopResponseQuery {
    pub source: FullLoopResponseSource,
    pub velocity_factor: f64,
}
impl Default for FullLoopResponseQuery {
    /// Selects configured transfer and the existing 0.87 uniform-cable diagnostic convention.
    /// # Returns
    /// Passive explicit source/ruler parameters; no receiver estimate is synthesized.
    fn default() -> Self {
        Self {
            source: FullLoopResponseSource::Configured,
            velocity_factor: 0.87,
        }
    }
}
/// Full original bounded 4K/8K response curves and band-limited impulse diagnostics.
#[derive(Serialize)]
#[non_exhaustive]
pub struct FullLoopResponse {
    pub source: FullLoopResponseSource,
    pub reference_plane: &'static str,
    pub channel_symbol_index: Option<u64>,
    pub zero_frequency_hz: merlin_dsp::types::rf::FrequencyHz,
    pub spacing_hz: merlin_dsp::types::rf::CarrierSpacingHz,
    pub velocity_factor: f64,
    pub diagnostics: FullLoopResponseDiagnostics,
    pub group_delay_us: Vec<Option<crate::types::SignalTimeUs>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// Errors against the independently estimated transfer on valid active bins.
    pub compensation: Option<CompensationMetrics>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// Realization error from the executed channel before receiver correction.
    pub filter_fit: Option<crate::api::FilterDiagnostics>,
}

impl FullLoopResult {
    /// Returns applied H, a retained receiver H-hat, or their post-reception diagonal ratio.
    /// # Arguments
    /// * `query` - Explicit source and finite velocity factor in (0,1].
    /// # Returns
    /// Owned original-bin curves with excluded gaps and signed band-limited delay diagnostics.
    /// Applied H comes from the realized static filter and existing channel composition.
    /// A residual uses the same physical bins as the selected estimate and omits deep nulls.
    /// Long-memory interference must be assessed with the received waveform and decoder.
    /// # Errors
    /// Rejects absent/incomplete receiver observations, invalid geometry/velocity and numerical
    /// errors. Missing receiver estimates never fall back to configured or supplied H.
    pub fn response(&self, query: FullLoopResponseQuery) -> ApiResult<FullLoopResponse> {
        let settings = &self.job.settings;
        let layout = CarrierLayout::new(&settings.transmission, &settings.layout)?;
        let configured = || {
            prepare_channel(
                &settings.transmission,
                &layout,
                &settings.impairments,
                settings.llr_variance,
                &settings.channel_filter,
            )
        };
        let mask = |values: &[crate::types::IqPair]| {
            values
                .iter()
                .zip(layout.static_roles())
                .map(|(p, role)| (*role != PhysicalCarrierRole::Excluded).then_some(*p))
                .collect::<Vec<_>>()
        };
        let mut compensation = None;
        let mut filter_fit = None;
        let (masked, channel_symbol_index, reference_plane) = match query.source {
            FullLoopResponseSource::Configured => {
                let prepared = configured()?;
                filter_fit = prepared.filter.map(|f| f.diagnostics().clone());
                (
                    mask(&prepared.plan.response),
                    None,
                    "configured_channel_transfer_before_receiver",
                )
            }
            FullLoopResponseSource::ReceiverEstimate { snapshot }
            | FullLoopResponseSource::Residual { snapshot } => {
                let event = selected(self, FullLoopStage::RxChannelEstimate, snapshot)?;
                let FullLoopStageData::Iq(values) = &event.data else {
                    return Err(super::super::super::error::invalid(
                        "Retained H-hat is not complex I/Q",
                    ));
                };
                if event.element_start != 0 || values.len() != layout.static_roles().len() {
                    return Err(ApiError::new(
                        ErrorCode::MissingCoverage,
                        "Receiver H-hat requires the complete original physical grid",
                    ));
                }
                if matches!(query.source, FullLoopResponseSource::Residual { .. }) {
                    if !settings.impairment_timeline.is_empty() {
                        return Err(ApiError::new(ErrorCode::UnsupportedCapability,
                            "Residual diagnostics require a static applied transfer at the retained symbol."));
                    }
                    let prepared = configured()?;
                    filter_fit = prepared.filter.map(|f| f.diagnostics().clone());
                    let (ratio, metrics) = super::compensation::compare(
                        &mask(&prepared.plan.response),
                        values,
                        settings.transmission.subcarrier_spacing.frequency_hz(),
                    );
                    compensation = Some(metrics);
                    (
                        ratio,
                        event.context.channel_symbol_index,
                        "diagonal_applied_over_receiver_estimate",
                    )
                } else {
                    (
                        mask(values),
                        event.context.channel_symbol_index,
                        "receiver_estimated_channel_transfer",
                    )
                }
            }
        };
        Ok(FullLoopResponse {
            source: query.source,
            reference_plane,
            channel_symbol_index,
            zero_frequency_hz: settings.layout.zero_frequency_hz,
            spacing_hz: settings.transmission.subcarrier_spacing.frequency_hz(),
            velocity_factor: query.velocity_factor,
            group_delay_us: crate::api::channel::phase_trace(
                &masked,
                settings.transmission.subcarrier_spacing.frequency_hz(),
            )
            .group_delay_us,
            compensation,
            filter_fit,
            diagnostics: response_diagnostics(
                settings.transmission.subcarrier_spacing,
                &masked,
                query.velocity_factor,
            )?,
        })
    }
}
