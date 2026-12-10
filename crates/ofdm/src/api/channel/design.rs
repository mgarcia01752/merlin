/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Immutable public DS transfer design. Original measured H is borrowed only for admission.
use super::*;
use crate::types::{channel_response::PhaseDegrees, SignalTimeUs};
use crate::{
    api::{error::invalid, FrequencyGrid},
    common::constants::DOWNSTREAM_SAMPLES_PER_MICROSECOND,
    types::IqPair,
};
use serde::Serialize;

/// Complete original-grid comparison, with causal taps in the waveform filter's voltage units.
#[derive(Serialize)]
pub struct ChannelDesignPreview {
    pub grid: FrequencyGrid,
    pub intended: Vec<Option<IqPair>>,
    pub realized: Vec<Option<IqPair>>,
    pub magnitude_db: Vec<Option<f64>>,
    pub wrapped_degrees: Vec<Option<PhaseDegrees>>,
    pub unwrapped_degrees: Vec<Option<PhaseDegrees>>,
    pub group_delay_us: Vec<Option<SignalTimeUs>>,
    pub coefficients: Vec<IqPair>,
    pub diagnostics: FilterDiagnostics,
    pub path_plan: ChannelPathPlan,
    pub modified_from_preset: bool,
}
impl ChannelDesignRequest {
    /// Start a derived design from the original decoded frame and explicit causal-fit policy.
    /// The snapshot stores the decoded digest and original carrier grid. It borrows no capture bytes.
    /// Maximum delay and shift are sample counts. Error limits are absolute complex-voltage errors.
    /// Invalid fit bounds reject before the caller has any new state to apply.
    pub fn from_capture(
        capture: &ChannelEstimate,
        max_delay_samples: usize,
        causal_shift_samples: usize,
        maximum_rms_error: f64,
        maximum_bin_error: f64,
    ) -> ApiResult<Self> {
        let mut recipe = Self::unity(capture.grid().clone());
        recipe.baseline = ChannelDesignBaseline::Capture {
            decoded_sha256: capture.frame().source.sha256.clone(),
            max_delay_samples,
            causal_shift_samples,
            maximum_rms_error,
            maximum_bin_error,
        };
        recipe.paths()?;
        Ok(recipe)
    }

    /// Returns actual owned recipe bytes, entries and shared roots including its fixed root.
    /// Fails on a checked footprint overflow without allocating or mutating.
    pub fn retained_footprint(&self) -> ApiResult<RetainedFootprint> {
        merlin_api::retention_support::retained_footprint(self)
            .ok_or_else(|| invalid("Design recipe footprint overflow."))
    }
    /// Decodes bounded UTF-8 versioned recipe bytes and validates their physical path parameters.
    /// Capture association and fit remain dependent on the supplied original at preview or execution.
    pub fn from_json(bytes: &[u8]) -> ApiResult<Self> {
        if bytes.len() > MAX_CHANNEL_CONFIGURATION_BYTES {
            return Err(ApiError::new(
                ErrorCode::ResourceLimit,
                "Design recipe exceeds channel transport limit.",
            ));
        }
        let recipe: Self = serde_json::from_slice(bytes).map_err(|e| invalid(e.to_string()))?;
        recipe.paths()?;
        Ok(recipe)
    }
    /// Builds immutable executable channel configuration with existing power and loss settings.
    /// No simulation starts. Invalid physical inputs reject before changing accepted state.
    pub fn build(
        &self,
        additional_loss: AdditionalLoss,
        power: PowerConditioning,
    ) -> ApiResult<ChannelConfiguration> {
        ChannelConfiguration::new(ChannelConfigurationInput {
            additional_loss,
            power,
            filter: ChannelFilterSettings::Designed {
                recipe: Box::new(self.clone()),
            },
        })
    }
    /// Previews the requested and fitted voltage response for the supplied original capture or unity.
    /// Preserves original grid gaps and bytes. Returns at most one 4K/8K grid and 2,049 causal taps.
    /// Rejects mismatched identity, malformed geometry, unsupported inverses and out-of-budget fits.
    pub fn preview(&self, capture: Option<&ChannelEstimate>) -> ApiResult<ChannelDesignPreview> {
        let path_plan = self.paths()?;
        let spacing = self.spacing()?;
        let size = spacing.fft_samples() as usize;
        let first = usize::from(self.grid.first_subcarrier_index);
        let original = match (&self.baseline, capture) {
            (ChannelDesignBaseline::Unity, None) => vec![Some([1.0, 0.0]); self.grid.sample_count],
            (ChannelDesignBaseline::Capture { decoded_sha256, .. }, Some(h))
                if h.grid() == &self.grid && h.frame().source.sha256 == *decoded_sha256 =>
            {
                h.frame().iq.clone()
            }
            _ => {
                return Err(invalid(
                    "Supply the exact baseline capture and grid declared by this design.",
                ))
            }
        };
        let mut base = vec![[1.0, 0.0]; size];
        let mut active = vec![false; size];
        for (i, p) in original.iter().enumerate() {
            if let Some(v) = p {
                base[first + i] = *v;
                active[first + i] = true;
            }
        }
        let plan = self.prepare(spacing, &base, &active)?;
        let realized: Vec<_> = original
            .iter()
            .enumerate()
            .map(|(i, p)| p.map(|_| plan.response()[first + i]))
            .collect();
        let intended: Vec<_> = original
            .iter()
            .enumerate()
            .map(|(i, p)| {
                p.map(|baseline| {
                    let bin = (first + i) as f64 - size as f64 / 2.0;
                    let mut sum = [0.0; 2];
                    for path in &path_plan.paths {
                        let angle = -std::f64::consts::TAU
                            * bin
                            * path.requested_delay_us
                            * DOWNSTREAM_SAMPLES_PER_MICROSECOND
                            / size as f64;
                        let (s, c) = angle.sin_cos();
                        sum[0] += path.gain[0] * c - path.gain[1] * s;
                        sum[1] += path.gain[0] * s + path.gain[1] * c;
                    }
                    [
                        sum[0] * baseline[0] - sum[1] * baseline[1],
                        sum[0] * baseline[1] + sum[1] * baseline[0],
                    ]
                })
            })
            .collect();
        let mut diagnostics = plan.diagnostics().clone();
        let mut sq = 0.0;
        let mut max: f64 = 0.0;
        let mut count = 0;
        for (i, (a, b)) in intended.iter().zip(&realized).enumerate() {
            if let (Some(a), Some(b)) = (a, b) {
                let angle = -std::f64::consts::TAU
                    * ((first + i) as f64 - size as f64 / 2.0)
                    * diagnostics.causal_shift_samples as f64
                    / size as f64;
                let (s, c) = angle.sin_cos();
                let e = (a[0] * c - a[1] * s - b[0]).hypot(a[0] * s + a[1] * c - b[1]);
                max = max.max(e);
                sq += e * e;
                count += 1;
            }
        }
        diagnostics.maximum_complex_error = max;
        diagnostics.rms_complex_error = (sq / count as f64).sqrt();
        let PhaseTrace {
            wrapped_degrees,
            unwrapped_degrees,
            group_delay_us,
        } = phase_trace(&realized, self.grid.spacing_hz);
        Ok(ChannelDesignPreview {
            grid: self.grid.clone(),
            magnitude_db: realized
                .iter()
                .map(|p| {
                    crate::scenario::measurement_view::response_value(
                        *p,
                        crate::scenario::measurement_view::ResponseMetric::GainDb,
                    )
                })
                .collect(),
            intended,
            realized,
            wrapped_degrees,
            unwrapped_degrees,
            group_delay_us,
            coefficients: plan.coefficients().to_vec(),
            diagnostics,
            path_plan,
            modified_from_preset: self.modified_from_preset(),
        })
    }
}
/// Original-bin phase and delay diagnostics with independent gap handling.
pub(crate) struct PhaseTrace {
    pub wrapped_degrees: Vec<Option<PhaseDegrees>>,
    pub unwrapped_degrees: Vec<Option<PhaseDegrees>>,
    pub group_delay_us: Vec<Option<SignalTimeUs>>,
}
/// Unwrap each contiguous non-null run and difference adjacent carrier centers (at the right bin).
pub(crate) fn phase_trace(
    values: &[Option<IqPair>],
    spacing: merlin_dsp::types::rf::CarrierSpacingHz,
) -> PhaseTrace {
    let mut wrapped = Vec::with_capacity(values.len());
    let mut unwrapped = Vec::with_capacity(values.len());
    let mut delay = Vec::with_capacity(values.len());
    let mut previous: Option<(f64, f64)> = None;
    for point in values {
        let phase = point
            .filter(|p| p[0].hypot(p[1]) >= 1e-6)
            .map(|p| p[1].atan2(p[0]).to_degrees());
        let delta = phase
            .zip(previous)
            .map(|(now, (before, _))| (now - before + 180.0).rem_euclid(360.0) - 180.0);
        let phi = delta
            .zip(previous)
            .map(|(d, (_, total))| total + d)
            .or(phase);
        wrapped.push(phase);
        unwrapped.push(phi);
        delay.push(delta.map(|d| {
            -d * merlin_dsp::common::constants::MICROSECONDS_PER_SECOND
                / (360.0 * f64::from(spacing))
        }));
        previous = phase.zip(phi);
    }
    PhaseTrace {
        wrapped_degrees: wrapped,
        unwrapped_degrees: unwrapped,
        group_delay_us: delay,
    }
}
