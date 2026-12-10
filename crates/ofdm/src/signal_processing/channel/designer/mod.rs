/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Downstream transfer design, referenced to complex baseband DC and the direct arrival.
use super::filter::{
    ChannelFilterPlan, ChannelFilterSettings, EchoPath, MAX_ECHO_PATHS, MAX_FILTER_DELAY_SAMPLES,
};
use crate::types::channel_response::{
    AttenuationDb, EchoLevelDbc, PhaseDegrees, ResistanceOhms, SeparationMetres, TransferError,
    VelocityFactor,
};
use crate::{
    common::constants::{DOWNSTREAM_SAMPLES_PER_MICROSECOND, SPEED_OF_LIGHT_METRES_PER_SECOND},
    error::invalid,
    scenario::FrequencyGrid,
    transmission::SubcarrierSpacing,
    types::{IqPair, SignalTimeUs},
    SimulationError,
};
use merlin_api::{
    retention_support::{fixed_children, RetainedPayload},
    RetainedFootprint,
};
use serde::{Deserialize, Serialize};
mod presets;
pub use presets::{EchoPreset, EchoPresetDescription};

/// Current persisted downstream design recipe revision.
pub const CHANNEL_DESIGN_VERSION: u8 = 1;
/// Voltage amplitude dB equals twice the power-ratio logarithmic factor.
const VOLTAGE_DB: f64 = 2.0 * crate::common::constants::POWER_RATIO_DECIBEL_FACTOR;
/// Typical coax characteristic impedance in ohms.
pub const COAX_REFERENCE_OHMS: ResistanceOhms = 75.0;

/// Delay, level relative to the direct voltage and phase at baseband DC.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndependentEcho {
    pub enabled: bool,
    pub delay_us: SignalTimeUs,
    pub level_dbc: EchoLevelDbc,
    pub phase_degrees: PhaseDegrees,
}
/// Passive inward-facing voltage reflection at an interface, at the phase reference.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ReflectionCoefficient {
    /// Load resistance seen from within the cavity in ohms.
    Resistance { ohms: ResistanceOhms },
    /// Return loss in dB paired with an explicit voltage-reflection phase.
    ReturnLoss {
        db: AttenuationDb,
        phase_degrees: PhaseDegrees,
    },
}
/// Two reciprocal steps bounding one uniform line, relative to the direct arrival.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReflectionTunnel {
    pub line_ohms: ResistanceOhms,
    pub near: ReflectionCoefficient,
    pub far: ReflectionCoefficient,
    pub separation_metres: SeparationMetres,
    pub velocity_factor: VelocityFactor,
    pub one_way_loss_db: AttenuationDb,
    pub maximum_round_trips: usize,
    pub minimum_level_dbc: EchoLevelDbc,
}
/// Original transfer source and explicit causal realization policy for imported captures.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ChannelDesignBaseline {
    Unity,
    Capture {
        decoded_sha256: String,
        max_delay_samples: usize,
        causal_shift_samples: usize,
        maximum_rms_error: TransferError,
        maximum_bin_error: TransferError,
    },
}
/// Versioned recipe on the original physical grid, with paths in excess-delay order on realization.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelDesignRequest {
    pub version: u8,
    pub grid: FrequencyGrid,
    pub baseline: ChannelDesignBaseline,
    pub preset: EchoPreset,
    pub echoes: Vec<IndependentEcho>,
    pub tunnel: Option<ReflectionTunnel>,
}
/// Intended delay and complex voltage gain before quantization on the sample clock.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct DesignPath {
    pub requested_delay_us: SignalTimeUs,
    pub realized_delay_samples: usize,
    pub realized_delay_us: SignalTimeUs,
    pub gain: IqPair,
}
/// Finite echo expansion and upper bound on omitted recursive voltage relative to the direct path.
#[derive(Debug, Serialize)]
pub struct ChannelPathPlan {
    pub paths: Vec<DesignPath>,
    pub omitted_relative_voltage_bound: f64,
}
fn mul(a: IqPair, b: IqPair) -> IqPair {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}
fn magnitude(a: IqPair) -> f64 {
    a[0].hypot(a[1])
}
fn polar(amplitude: f64, degrees: f64) -> IqPair {
    let (s, c) = degrees.to_radians().sin_cos();
    [amplitude * c, amplitude * s]
}
fn path(us: f64, gain: IqPair) -> Result<DesignPath, SimulationError> {
    let ticks = us * DOWNSTREAM_SAMPLES_PER_MICROSECOND;
    if !ticks.is_finite() || !(0.0..=MAX_FILTER_DELAY_SAMPLES as f64).contains(&ticks) {
        return Err(invalid("Echo delay exceeds the continuous sample memory."));
    }
    if !gain.iter().all(|component| component.is_finite()) {
        return Err(invalid(
            "Echo voltage gain exceeds the representable range.",
        ));
    }
    let samples = ticks.round() as usize;
    Ok(DesignPath {
        requested_delay_us: us,
        realized_delay_samples: samples,
        realized_delay_us: samples as f64 / DOWNSTREAM_SAMPLES_PER_MICROSECOND,
        gain,
    })
}
impl ReflectionCoefficient {
    fn gain(self, z: f64) -> Result<IqPair, SimulationError> {
        let value = match self {
            Self::Resistance { ohms } if ohms.is_finite() && ohms > 0.0 => {
                let ratio = ohms / z;
                [(ratio - 1.0) / (ratio + 1.0), 0.0]
            }
            Self::ReturnLoss { db, phase_degrees }
                if db.is_finite() && db > 0.0 && phase_degrees.is_finite() =>
            {
                polar(10f64.powf(-db / VOLTAGE_DB), phase_degrees)
            }
            _ => {
                return Err(invalid(
                    "Use positive finite resistance or positive return loss and a finite reflection phase.",
                ))
            }
        };
        if magnitude(value) >= 1.0 || !magnitude(value).is_finite() {
            return Err(invalid("Reflection magnitude must be below unity."));
        }
        Ok(value)
    }
}
impl ReflectionTunnel {
    fn expand(self) -> Result<ChannelPathPlan, SimulationError> {
        if !self.line_ohms.is_finite()
            || self.line_ohms <= 0.0
            || !self.separation_metres.is_finite()
            || self.separation_metres <= 0.0
            || !(0.0 < self.velocity_factor && self.velocity_factor <= 1.0)
            || !self.one_way_loss_db.is_finite()
            || self.one_way_loss_db < 0.0
            || self.maximum_round_trips >= MAX_ECHO_PATHS
            || !self.minimum_level_dbc.is_finite()
            || self.minimum_level_dbc > 0.0
        {
            return Err(invalid(
                "Invalid cavity geometry, propagation loss, recursion order or echo threshold.",
            ));
        }
        let a = self.near.gain(self.line_ohms)?;
        let b = self.far.gain(self.line_ohms)?;
        let loss = 10f64.powf(-self.one_way_loss_db / VOLTAGE_DB);
        let direct = mul([1.0 - a[0], -a[1]], [1.0 + b[0], b[1]]).map(|v| v * loss);
        let ratio = mul(a, b).map(|v| v * loss * loss);
        let period_us = 2.0 * self.separation_metres
            / (self.velocity_factor * SPEED_OF_LIGHT_METRES_PER_SECOND)
            * merlin_dsp::common::constants::MICROSECONDS_PER_SECOND;
        let threshold = 10f64.powf(self.minimum_level_dbc / VOLTAGE_DB);
        let mut relative = ratio;
        let mut paths = vec![path(0.0, direct)?];
        for order in 1..=self.maximum_round_trips {
            if magnitude(relative) == 0.0 || magnitude(relative) < threshold {
                break;
            }
            paths.push(path(period_us * order as f64, mul(direct, relative))?);
            relative = mul(relative, ratio);
        }
        Ok(ChannelPathPlan {
            paths,
            omitted_relative_voltage_bound: magnitude(relative) / (1.0 - magnitude(ratio)),
        })
    }
}
impl ChannelDesignRequest {
    /// Creates a unity draft on the supplied original carrier grid. Build validates its geometry.
    pub fn unity(grid: FrequencyGrid) -> Self {
        Self {
            version: CHANNEL_DESIGN_VERSION,
            grid,
            baseline: ChannelDesignBaseline::Unity,
            preset: EchoPreset::NoEcho,
            echoes: Vec::new(),
            tunnel: None,
        }
    }
    /// Validates bounded paths and returns the intended and realized delay of each transmitted copy.
    /// Rejects invalid grids, unknown versions, passive-model errors and coincident quantized delays.
    pub fn paths(&self) -> Result<ChannelPathPlan, SimulationError> {
        self.grid.validate()?;
        let n = self.spacing()?.fft_samples() as usize;
        if self.version != CHANNEL_DESIGN_VERSION
            || usize::from(self.grid.first_subcarrier_index) + self.grid.sample_count > n
            || self.echoes.len() >= MAX_ECHO_PATHS
        {
            return Err(invalid(
                "Unsupported recipe version, carrier grid or independent echo count.",
            ));
        }
        if let ChannelDesignBaseline::Capture { decoded_sha256, .. } = &self.baseline {
            if decoded_sha256.len() != 64 || !decoded_sha256.bytes().all(|v| v.is_ascii_hexdigit())
            {
                return Err(invalid("A capture baseline requires its decoded SHA-256."));
            }
            if let Some(fit) = self.baseline.fit() {
                fit.validate()?;
            }
        }
        let mut plan = if let Some(tunnel) = self.tunnel {
            tunnel.expand()?
        } else {
            ChannelPathPlan {
                paths: vec![path(0.0, [1.0, 0.0])?],
                omitted_relative_voltage_bound: 0.0,
            }
        };
        let direct = plan.paths[0].gain;
        for echo in &self.echoes {
            if !echo.level_dbc.is_finite()
                || !echo.phase_degrees.is_finite()
                || !echo.delay_us.is_finite()
                || echo.delay_us <= 0.0
            {
                return Err(invalid(
                    "Echo delay must be positive, and phase and level finite.",
                ));
            }
            let addition = path(
                echo.delay_us,
                mul(
                    direct,
                    polar(10f64.powf(echo.level_dbc / VOLTAGE_DB), echo.phase_degrees),
                ),
            )?;
            if echo.enabled {
                plan.paths.push(addition);
            }
        }
        plan.paths.sort_by_key(|p| p.realized_delay_samples);
        plan.filter().validate()?;
        Ok(plan)
    }
    /// Returns the supported FFT spacing for the recipe. Other grid spacings reject.
    pub fn spacing(&self) -> Result<SubcarrierSpacing, SimulationError> {
        [SubcarrierSpacing::Khz25, SubcarrierSpacing::Khz50]
            .into_iter()
            .find(|s| s.frequency_hz() == self.grid.spacing_hz)
            .ok_or_else(|| invalid("Expected a downstream 25 or 50 kHz grid."))
    }
    /// Reports whether the current echo recipe differs from its selected registry entry.
    pub fn modified_from_preset(&self) -> bool {
        self.preset != EchoPreset::Custom
            && (self.tunnel.is_some() || self.echoes != self.preset.echoes())
    }
    pub(crate) fn prepare(
        &self,
        spacing: SubcarrierSpacing,
        response: &[IqPair],
        active: &[bool],
    ) -> Result<ChannelFilterPlan, SimulationError> {
        if self.spacing()? != spacing {
            return Err(invalid(
                "Designer carrier spacing differs from the simulation.",
            ));
        }
        let plan = self.paths()?;
        let n = spacing.fft_samples() as usize;
        let unity = vec![[1.0, 0.0]; n];
        let echoes = plan
            .filter()
            .prepare(spacing, &unity, active)?
            .ok_or_else(|| invalid("Missing echo filter."))?;
        match self.baseline.fit() {
            None => Ok(echoes),
            Some(fit) => {
                let target = response
                    .iter()
                    .zip(echoes.response())
                    .map(|(a, b)| mul(*a, *b))
                    .collect::<Vec<_>>();
                fit.prepare(spacing, &target, active)?
                    .ok_or_else(|| invalid("Missing composite FIR."))
            }
        }
    }
}
impl ChannelPathPlan {
    fn filter(&self) -> ChannelFilterSettings {
        ChannelFilterSettings::Echoes {
            paths: self
                .paths
                .iter()
                .map(|p| EchoPath {
                    delay_samples: p.realized_delay_samples,
                    gain: p.gain,
                })
                .collect(),
        }
    }
}
impl ChannelDesignBaseline {
    fn fit(&self) -> Option<ChannelFilterSettings> {
        match self {
            Self::Unity => None,
            Self::Capture {
                max_delay_samples,
                causal_shift_samples,
                maximum_rms_error,
                maximum_bin_error,
                ..
            } => Some(ChannelFilterSettings::CapturedFir {
                max_delay_samples: *max_delay_samples,
                causal_shift_samples: *causal_shift_samples,
                maximum_rms_error: *maximum_rms_error,
                maximum_bin_error: *maximum_bin_error,
            }),
        }
    }
}
impl RetainedPayload for IndependentEcho {
    fn retained_children(&self) -> Option<RetainedFootprint> {
        fixed_children(self)
    }
}
impl RetainedPayload for ChannelDesignRequest {
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let capture = match &self.baseline {
            ChannelDesignBaseline::Unity => None,
            ChannelDesignBaseline::Capture { decoded_sha256, .. } => Some(decoded_sha256),
        };
        merlin_api::retention_support::sum([
            self.echoes.retained_children(),
            capture.map_or_else(
                || Some(Default::default()),
                RetainedPayload::retained_children,
            ),
        ])
    }
}
