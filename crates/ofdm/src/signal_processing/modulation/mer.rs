/*
 * Copyright 2026 PNM Viewer contributors
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Full-capture decision-directed MER in decoded amplitude coordinates.
use super::reference_for_order;
use crate::{error::invalid, types::IqPair, SimulationError};
use merlin_dsp::{
    qam::measured_rms_evm,
    types::qam::{
        ConstellationOrder, IqAmplitude, MerDecibels, ReferenceAmplitude, RmsEvmPercent,
        SquaredIqTotal, SumOfSquaredIqError, SumOfSquaredReferenceIq, SuppliedSampleCount,
    },
};
use serde::Serialize;

/// Availability and exceptional conditions; JSON never encodes NaN or infinity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MerStatus {
    Available,
    PerfectReference,
    NoSamples,
    InvalidSamples,
    SampleCountMismatch,
    ZeroSignalPower,
    NonFiniteResult,
    UnsupportedModulation,
}

/// Power sums use every received sample and its corresponding reference symbol.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct MerResult {
    pub mer_db: Option<MerDecibels>,
    /// Number of supplied soft samples, including invalid entries.
    pub sample_count: SuppliedSampleCount,
    /// Sum of I_ref² + Q_ref² across the supplied symbol pairs.
    pub signal_power: Option<SquaredIqTotal>,
    /// Sum of squared received-minus-reference I and Q differences.
    pub error_power: Option<SquaredIqTotal>,
    pub rms_evm_percent: Option<RmsEvmPercent>,
    pub calculation_status: MerStatus,
}
impl MerResult {
    /// Describes an unavailable measurement without inventing finite measurements.
    /// # Arguments
    /// * `sample_count` - Original soft-sample count, including invalid entries.
    /// * `status` - Reason the measurement cannot be calculated.
    /// # Returns
    /// A structured result with null numeric measurements.
    pub fn unavailable(sample_count: SuppliedSampleCount, status: MerStatus) -> Self {
        Self {
            mer_db: None,
            sample_count,
            signal_power: None,
            error_power: None,
            rms_evm_percent: None,
            calculation_status: status,
        }
    }
}

/// Records whether any supplied symbol or its reference was missing or nonfinite.
#[derive(Default, PartialEq)]
enum SampleValidity {
    #[default]
    Valid,
    Invalid,
}

/// Counts supplied samples and accumulates the paired I/Q sums for a downstream MER reading.
#[derive(Default)]
struct MerAccumulator {
    supplied_samples: SuppliedSampleCount,
    reference_energy: SumOfSquaredReferenceIq,
    error_energy: SumOfSquaredIqError,
    input_validity: SampleValidity,
}
impl MerAccumulator {
    fn push(&mut self, soft: Option<IqPair>, hard: Option<IqPair>) {
        self.supplied_samples += 1;
        let (Some(soft), Some(hard)) = (soft, hard) else {
            self.input_validity = SampleValidity::Invalid;
            return;
        };
        if !soft.into_iter().chain(hard).all(f64::is_finite) {
            self.input_validity = SampleValidity::Invalid;
            return;
        }
        self.reference_energy = self.reference_energy.including(hard);
        self.error_energy = self.error_energy.including(soft, hard);
    }
    fn finish(self, expected_count: SuppliedSampleCount) -> MerResult {
        let status = if self.supplied_samples != expected_count {
            Some(MerStatus::SampleCountMismatch)
        } else if self.supplied_samples == 0 {
            Some(MerStatus::NoSamples)
        } else if self.input_validity == SampleValidity::Invalid {
            Some(MerStatus::InvalidSamples)
        } else if !self.reference_energy.total().is_finite()
            || !self.error_energy.total().is_finite()
        {
            Some(MerStatus::NonFiniteResult)
        } else {
            None
        };
        if let Some(status) = status {
            return MerResult::unavailable(self.supplied_samples, status);
        }
        let mut result = MerResult {
            signal_power: Some(self.reference_energy.total()),
            error_power: Some(self.error_energy.total()),
            ..MerResult::unavailable(self.supplied_samples, MerStatus::ZeroSignalPower)
        };
        if self.reference_energy.total() == 0.0 {
            return result;
        }
        if self.error_energy.total() == 0.0 {
            result.calculation_status = MerStatus::PerfectReference;
            result.rms_evm_percent = Some(0.0);
            return result;
        }
        // Log differences avoid overflowing the intermediate power ratio.
        let mer_db = merlin_dsp::common::constants::POWER_RATIO_DECIBEL_FACTOR
            * (self.reference_energy.total().log10() - self.error_energy.total().log10());
        let rms_evm_percent = measured_rms_evm(self.reference_energy, self.error_energy);
        if !mer_db.is_finite() || rms_evm_percent.is_none() {
            result.calculation_status = MerStatus::NonFiniteResult;
            return result;
        }
        result.mer_db = Some(mer_db);
        result.rms_evm_percent = rms_evm_percent;
        result.calculation_status = MerStatus::Available;
        result
    }
}

/// Calculates MER from explicitly paired decoded soft and reference coordinates.
/// # Arguments
/// * `soft` - Received I/Q amplitudes; no rescaling, clipping or rejection.
/// * `hard` - One corresponding ideal I/Q symbol per soft sample, in order.
/// # Returns
/// f64 power sums, MER and RMS EVM, or a structured exceptional status.
/// Zero error is perfect_reference with null MER rather than a finite substitute.
/// Mismatched lengths and invalid samples invalidate the entire measurement.
pub fn calculate_mer(soft: &[IqPair], hard: &[IqPair]) -> MerResult {
    if soft.len() != hard.len() {
        return MerResult::unavailable(soft.len(), MerStatus::SampleCountMismatch);
    }
    let mut accumulator = MerAccumulator::default();
    for (&soft, &hard) in soft.iter().zip(hard) {
        accumulator.push(Some(soft), Some(hard));
    }
    accumulator.finish(soft.len())
}

/// Calculates MER from a bounded stream of matched received/reference I/Q pairs.
/// # Arguments
/// * `pairs` - Actual received sample followed by its known corresponding TX symbol.
/// # Returns
/// Typed power sums and explicit status; all supplied pairs contribute, without fitting.
/// This remains independent of Qt, receiver decisions and transport ownership.
pub fn calculate_mer_pairs(pairs: impl IntoIterator<Item = (IqPair, IqPair)>) -> MerResult {
    let mut accumulator = MerAccumulator::default();
    for (received, reference) in pairs {
        accumulator.push(Some(received), Some(reference));
    }
    let count = accumulator.supplied_samples;
    accumulator.finish(count)
}

// Index actual reference rows rather than assuming a square constellation or
// fixed symbol spacing. Cross-QAM rows have different lengths/missing corners.
/// Groups the in-phase amplitudes sharing one reference quadrature coordinate.
struct ReferenceRow {
    quadrature: IqAmplitude,
    in_phase: Vec<IqAmplitude>,
}
/// Indexes mapper symbols by row to find the closest nominal I/Q point.
struct Slicer {
    rows: Vec<ReferenceRow>,
}
impl Slicer {
    fn new(reference: &[IqPair]) -> Self {
        let mut points = reference.to_vec();
        points.sort_by(|first, second| {
            first[1]
                .total_cmp(&second[1])
                .then(first[0].total_cmp(&second[0]))
        });
        let mut rows: Vec<ReferenceRow> = Vec::new();
        for point in points {
            if rows.last().is_none_or(|row| row.quadrature != point[1]) {
                rows.push(ReferenceRow {
                    quadrature: point[1],
                    in_phase: Vec::new(),
                });
            }
            rows.last_mut().unwrap().in_phase.push(point[0]);
        }
        Self { rows }
    }
    fn nearest(&self, sample: IqPair) -> IqPair {
        let mut nearest = self
            .rows
            .first()
            .map(|row| [row.in_phase[0], row.quadrature])
            .unwrap();
        let mut best_squared_distance = f64::INFINITY;
        for row in &self.rows {
            let quadrature_error = (sample[1] - row.quadrature).powi(2);
            if quadrature_error > best_squared_distance {
                continue;
            }
            let index = row
                .in_phase
                .partition_point(|coordinate| *coordinate < sample[0]);
            for candidate in [index.saturating_sub(1), index.min(row.in_phase.len() - 1)] {
                let squared_distance =
                    (sample[0] - row.in_phase[candidate]).powi(2) + quadrature_error;
                if squared_distance < best_squared_distance {
                    best_squared_distance = squared_distance;
                    nearest = [row.in_phase[candidate], row.quadrature];
                }
            }
        }
        nearest
    }
}

/// Reusable nearest-reference MER estimator in the reference amplitude plane.
/// Incorrect decisions under severe noise can make this estimate optimistic.
/// This does not use transmitter truth or compensate gain, phase or channel H.
pub struct MerCalculator {
    slicer: Slicer,
    amplitude: ReferenceAmplitude,
}
impl MerCalculator {
    /// Builds a bounded row index over the existing embedded constellation.
    /// # Arguments
    /// * `order` - Supported physical QAM order, including BPSK and QPSK.
    /// * `amplitude` - Known positive reference amplitude (two for boosted pilots).
    /// # Returns
    /// A reusable index with at most 16384 reference points.
    /// # Errors
    /// Rejects unsupported orders and nonfinite/nonpositive reference amplitudes.
    pub fn new(
        order: ConstellationOrder,
        amplitude: ReferenceAmplitude,
    ) -> Result<Self, SimulationError> {
        let reference = reference_for_order(usize::from(order))
            .ok_or_else(|| invalid("Unsupported MER constellation."))?;
        if !amplitude.is_finite() || amplitude <= 0.0 {
            return Err(invalid(
                "MER reference amplitude must be finite and positive.",
            ));
        }
        Ok(Self {
            slicer: Slicer::new(reference.iq),
            amplitude,
        })
    }

    /// Estimates MER from every supplied received sample, before display sampling.
    /// # Arguments
    /// * `samples` - Bounded caller-owned stream in original I/Q coordinates.
    /// # Returns
    /// Power sums, MER, EVM and explicit empty/invalid/perfect-reference status.
    /// No samples are dropped or fitted; zero error has null dB and zero EVM.
    /// Work uses row/pruned binary search, rather than scanning every QAM point.
    pub fn calculate(&self, samples: impl IntoIterator<Item = IqPair>) -> MerResult {
        let mut accumulator = MerAccumulator::default();
        for sample in samples {
            let normalized = [sample[0] / self.amplitude, sample[1] / self.amplitude];
            let hard = normalized.iter().all(|value| value.is_finite()).then(|| {
                let point = self.slicer.nearest(normalized);
                [point[0] * self.amplitude, point[1] * self.amplitude]
            });
            accumulator.push(Some(sample), hard);
        }
        let count = accumulator.supplied_samples;
        accumulator.finish(count)
    }
}
