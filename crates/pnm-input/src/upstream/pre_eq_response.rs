// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Read-only analysis of the admitted CM correction on its original physical carrier grid.
use docsis_ofdma::api::{ApiError, ApiResult, Iq, PhyError, PreEqOperation, Simulation};
use pnm::common::signal_processing::channel_response::{group_delay_seconds, magnitude_db};
use serde::{Deserialize, Serialize};

/// Coefficients supplied to the update versus the normalized bank applied at the CM.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CorrectionPlane {
    /// Complete admitted transmit correction, after playback and model normalization.
    #[default]
    Applied,
    /// Original snapshot or addressed SET/ADJUST input, before composition or normalization.
    Input,
}

/// Scalar measurement returned on the original carrier grid.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreEqMetric {
    /// Magnitude relative to unit coefficient amplitude, in dB.
    #[default]
    Magnitude,
    /// Signed phase-derived coefficient delay in nanoseconds.
    GroupDelay,
    /// Principal phase in degrees.
    Phase,
    /// Real coefficient component.
    Real,
    /// Imaginary coefficient component.
    Imaginary,
}

/// Provenance of the correction selected at an admitted activation.
#[derive(Debug, Clone, Copy, Serialize)]
pub enum CorrectionOperation {
    /// An initial unity bank.
    Unity,
    /// Initial non-unity bank.
    Initial,
    /// Complete bank replacement.
    Snapshot,
    /// Set addressed coefficients on the associated base.
    Set,
    /// Multiply addressed coefficients on the associated base.
    Adjust,
}

/// One immutable activation on the original base-grant symbol timeline.
#[derive(Debug, Serialize)]
pub struct CorrectionActivation {
    /// First active physical symbol.
    pub symbol: usize,
    /// Original plan-local bank identity.
    pub bank_id: u64,
    /// Initial bank or update role.
    pub operation: CorrectionOperation,
    /// Original corresponding-probe base, if required.
    pub base_bank: Option<u64>,
    /// Admitted probe identity, if required.
    pub probe: Option<u64>,
}

/// Provenance of the exact admitted PNM file or multipart source envelope.
#[derive(Debug, Serialize)]
pub struct PreEqOrigin {
    /// Digest of unchanged source bytes.
    pub sha256: String,
    /// Original byte count.
    pub octets: usize,
    /// Number of observed multipart messages, including retransmissions.
    pub captured_messages: Option<usize>,
}

/// Bounded pre-run measurement from native playback and RAVEN channel-response analysis.
#[derive(Debug, Serialize)]
pub struct PreEqResponse {
    /// Admitted bank and source inventory.
    pub activations: Vec<CorrectionActivation>,
    /// Index of the activation in effect at the requested symbol.
    pub selected: usize,
    /// Selected coefficient plane.
    pub plane: CorrectionPlane,
    /// Selected measurement and units.
    pub metric: PreEqMetric,
    /// Optional authoritative RF center for each physical FFT index.
    pub frequencies_hz: Option<Vec<u64>>,
    /// Native scalar per FFT bin. Undefined and unaddressed readings are absent.
    pub readings: Vec<Option<f64>>,
}

fn measure(samples: &[Option<[f64; 2]>], spacing: u32, metric: PreEqMetric) -> Vec<Option<f64>> {
    if metric == PreEqMetric::GroupDelay {
        let nanos_per_second = std::time::Duration::from_secs(1).as_nanos() as f64;
        return group_delay_seconds(samples, spacing)
            .into_iter()
            .map(|delay| delay.map(|seconds| seconds * nanos_per_second))
            .collect();
    }
    samples
        .iter()
        .map(|&sample| {
            let [i, q] = sample?;
            match metric {
                PreEqMetric::Magnitude => magnitude_db(sample),
                PreEqMetric::Phase if i == 0.0 && q == 0.0 => None,
                PreEqMetric::Phase => Some(q.atan2(i).to_degrees()),
                PreEqMetric::Real => Some(i),
                PreEqMetric::Imaginary => Some(q),
                PreEqMetric::GroupDelay => unreachable!(),
            }
        })
        .collect()
}

/// Analyzes a source or its applied correction without starting the simulation.
/// # Arguments
/// * `session` - Admitted upstream configuration including optional measured playback.
/// * `symbol` - Physical symbol in the configured base grant.
/// * `plane`, `metric` - Source or applied bank and requested scalar measurement.
/// # Returns
/// Full physical grid, before any display cropping. Group delay is the signed delay
/// of C; RAVEN differentiates each contiguous valid run independently.
/// # Errors
/// An unconfigured session or symbol outside the admitted base grant.
pub fn analyze_pre_eq(
    session: &Simulation,
    symbol: usize,
    plane: CorrectionPlane,
    metric: PreEqMetric,
) -> ApiResult<PreEqResponse> {
    let config = session.configuration().ok_or(ApiError::MissingSetting)?;
    let us = &config.us_configuration;
    if symbol >= us.grant().frames * us.waveform().frame_symbols() {
        return Err(PhyError::InvalidInput {
            field: "pre_eq.symbol",
        }
        .into());
    }
    let playback = config.pre_eq_updates.as_ref();
    let bank = match playback {
        Some(schedule) => schedule.at(symbol)?,
        None => &config.pre_eq,
    };
    let events = playback.map_or(&[][..], |schedule| schedule.events());
    let selected = events.partition_point(|event| event.symbol <= symbol);
    let initial_id = playback
        .and_then(|schedule| schedule.activations().next())
        .map_or(config.pre_eq.generation(), |(_, id)| id);
    let initial_unity = config
        .pre_eq
        .raw_coefficients()
        .iter()
        .all(|v| v.im == 0.0 && (v.re == 1.0 || v.re == 0.0))
        && config.pre_eq.is_unity();
    let mut activations = vec![CorrectionActivation {
        symbol: 0,
        bank_id: initial_id,
        operation: if initial_unity {
            CorrectionOperation::Unity
        } else {
            CorrectionOperation::Initial
        },
        base_bank: None,
        probe: None,
    }];
    for event in events {
        let (operation, base_bank, probe) = match &event.operation {
            PreEqOperation::Snapshot(_) => (CorrectionOperation::Snapshot, None, None),
            PreEqOperation::Initialize {
                base_bank, probe, ..
            } => (CorrectionOperation::Set, Some(*base_bank), Some(*probe)),
            PreEqOperation::Adjust {
                base_bank, probe, ..
            }
            | PreEqOperation::RangingAdjust {
                base_bank, probe, ..
            } => (CorrectionOperation::Adjust, Some(*base_bank), Some(*probe)),
        };
        activations.push(CorrectionActivation {
            symbol: event.symbol,
            bank_id: event.id,
            operation,
            base_bank,
            probe,
        });
    }
    let addressed = selected
        .checked_sub(1)
        .and_then(|index| match &events[index].operation {
            PreEqOperation::Snapshot(_) => None,
            PreEqOperation::Initialize { values, .. }
            | PreEqOperation::Adjust { values, .. }
            | PreEqOperation::RangingAdjust { values, .. } => Some(values),
        });
    let pair = |v: &Iq| Some([v.re, v.im]);
    let mut samples: Vec<_> = match (plane, addressed) {
        (CorrectionPlane::Input, Some(values)) => {
            let mut grid = vec![None; bank.raw_coefficients().len()];
            for (bin, value) in values {
                grid[*bin] = pair(value);
            }
            grid
        }
        (CorrectionPlane::Input, None) => bank.raw_coefficients().iter().map(pair).collect(),
        (CorrectionPlane::Applied, _) => bank.coefficients().iter().map(pair).collect(),
    };
    for &excluded in us.excluded() {
        samples[excluded] = None;
    }
    Ok(PreEqResponse {
        activations,
        selected,
        metric,
        plane,
        frequencies_hz: us.rf_centers(),
        readings: measure(&samples, us.waveform().numerology().spacing_hz(), metric),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_delay_uses_true_frequency_step_and_restarts_at_gaps() {
        const SPACING_HZ: u32 = 50_000;
        const SECONDS_PER_NS: f64 = 1e-9;
        for delay_ns in [-375.0, 210.0] {
            // Independent unit-amplitude pure delay, with unrelated phase after each gap.
            let sample = |index: usize, offset: f64| {
                let phase = offset
                    - std::f64::consts::TAU
                        * delay_ns
                        * SECONDS_PER_NS
                        * f64::from(SPACING_HZ)
                        * index as f64;
                Some([phase.cos(), phase.sin()])
            };
            let grid = [
                sample(0, 1.2),
                sample(1, 1.2),
                sample(2, 1.2),
                None,
                sample(4, -1.0),
                sample(5, -1.0),
                Some([0.0, 0.0]),
                sample(7, 2.1),
            ];
            let delays = measure(&grid, SPACING_HZ, PreEqMetric::GroupDelay);
            for index in [0, 1, 2, 4, 5] {
                assert!((delays[index].unwrap() - delay_ns).abs() < 1e-8);
            }
            for index in [3, 6, 7] {
                assert_eq!(delays[index], None);
            }
        }
    }
}
