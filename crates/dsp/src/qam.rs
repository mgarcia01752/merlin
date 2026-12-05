/*
 * Copyright 2026 PNM Viewer contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Passive nearest-symbol geometry expressed in a mapper's unit reference plane.

use crate::types::qam::{
    BoundaryParameter, DecisionSegment, IqPair, MapperBounds, RmsEvmPercent, SquaredIqTotal,
    SumOfSquaredIqError, SumOfSquaredReferenceIq,
};

/// One nearest-symbol edge at `origin + direction * t`. Absent bounds extend to infinity.
#[derive(Debug, serde::Serialize)]
pub struct DecisionBoundary {
    /// Point on the bisector in normalized I/Q.
    pub origin: IqPair,
    /// Direction along the edge.
    pub direction: IqPair,
    /// First parameter on the edge, if bounded.
    pub minimum: Option<BoundaryParameter>,
    /// Last parameter on the edge, if bounded.
    pub maximum: Option<BoundaryParameter>,
}

// Adapted from the pinned PNM decision-boundary viewport clipper.
impl DecisionBoundary {
    /// Clips a physical symbol boundary to a finite I/Q display window.
    /// # Arguments
    /// * `lower`, `upper` - Minimum/maximum I/Q coordinates of the viewport.
    /// # Returns
    /// Two finite endpoints, or None for invalid bounds, a missing intersection
    /// or a point-only contact. Clipping adds no artificial symbol boundaries.
    pub fn clipped(&self, lower: IqPair, upper: IqPair) -> Option<DecisionSegment> {
        if !lower
            .into_iter()
            .chain(upper)
            .chain(self.origin)
            .chain(self.direction)
            .all(f64::is_finite)
            || lower[0] >= upper[0]
            || lower[1] >= upper[1]
            || self.direction == [0.0, 0.0]
            || self
                .minimum
                .into_iter()
                .chain(self.maximum)
                .any(|value| !value.is_finite())
        {
            return None;
        }
        let mut minimum = self.minimum.unwrap_or(f64::NEG_INFINITY);
        let mut maximum = self.maximum.unwrap_or(f64::INFINITY);
        for axis in 0..2 {
            if self.direction[axis] == 0.0 {
                if self.origin[axis] < lower[axis] || self.origin[axis] > upper[axis] {
                    return None;
                }
                continue;
            }
            let first = (lower[axis] - self.origin[axis]) / self.direction[axis];
            let last = (upper[axis] - self.origin[axis]) / self.direction[axis];
            minimum = minimum.max(first.min(last));
            maximum = maximum.min(first.max(last));
        }
        if !minimum.is_finite() || !maximum.is_finite() || minimum >= maximum {
            return None;
        }
        let point = |parameter: BoundaryParameter| {
            [
                (self.origin[0] + self.direction[0] * parameter).clamp(lower[0], upper[0]),
                (self.origin[1] + self.direction[1] * parameter).clamp(lower[1], upper[1]),
            ]
        };
        Some([point(minimum), point(maximum)])
    }
}

/// Clips mathematical edges to a mapper's finite occupied display footprint.
/// # Arguments
/// * `edges` - Normalized nearest-symbol geometry, including infinite rays.
/// * `regions` - Contiguous row strips padded by half the mapper lattice pitch.
/// # Returns
/// Finite I/Q segments. Shared strip seams contribute at most one horizontal edge.
pub fn display_segments(
    edges: &[DecisionBoundary],
    regions: &[MapperBounds],
) -> Vec<DecisionSegment> {
    let mut result = Vec::new();
    for edge in edges {
        let mut segments: Vec<_> = regions
            .iter()
            .filter_map(|[lower, upper]| edge.clipped(*lower, *upper))
            .collect();
        // A horizontal edge exactly on a shared seam can appear in both strips.
        if edge.direction[1] == 0.0 && segments.len() > 1 {
            for segment in &mut segments {
                if segment[0][0] > segment[1][0] {
                    segment.swap(0, 1);
                }
            }
            segments.sort_by(|a, b| a[0][0].total_cmp(&b[0][0]));
            segments.dedup_by(|next, previous| {
                if next[0][0] <= previous[1][0] {
                    previous[1][0] = previous[1][0].max(next[1][0]);
                    return true;
                }
                false
            });
        }
        result.extend(segments);
    }
    result
}

/// Calculates pooled RMS error vector magnitude relative to the matched reference.
/// # Arguments
/// * `reference_energy`, `error_energy` - Linear sums over identical I/Q pairs.
/// # Returns
/// RMS EVM in percent, including zero for perfect agreement. Missing reference
/// power, invalid energies and unrepresentable results yield None.
pub fn rms_evm_percent(
    reference_energy: SquaredIqTotal,
    error_energy: SquaredIqTotal,
) -> Option<RmsEvmPercent> {
    measured_rms_evm(
        SumOfSquaredReferenceIq::from_total(reference_energy),
        SumOfSquaredIqError::from_total(error_energy),
    )
}

/// Computes RMS EVM from the reference symbols and their corresponding errors.
/// # Arguments
/// * `reference`, `error` - Squared I/Q sums from the same matched population.
/// # Returns
/// Percent, or None for missing reference power or an unrepresentable result.
/// A zero error on a positive reference yields zero.
/// ```compile_fail,E0308
/// use merlin_dsp::{qam::measured_rms_evm, types::qam::{SumOfSquaredReferenceIq, SumOfSquaredIqError}};
/// let reference = SumOfSquaredReferenceIq::default();
/// let error = SumOfSquaredIqError::default();
/// measured_rms_evm(error, reference);
/// ```
pub fn measured_rms_evm(
    reference: SumOfSquaredReferenceIq,
    error: SumOfSquaredIqError,
) -> Option<RmsEvmPercent> {
    let reference_energy = reference.total();
    let error_energy = error.total();
    const PERCENT_PER_UNIT: f64 = 100.0;
    if !reference_energy.is_finite() || reference_energy <= 0.0 || error_energy < 0.0 {
        return None;
    }
    let percent = error_energy.sqrt() / reference_energy.sqrt() * PERCENT_PER_UNIT;
    percent.is_finite().then_some(percent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_and_error_sums_count_distinct_contributions() {
        let reference = SumOfSquaredReferenceIq::default().including([3.0, 4.0]);
        let error = SumOfSquaredIqError::default().including([3.0, 3.0], [3.0, 4.0]);
        assert_eq!(reference.total(), 25.0);
        assert_eq!(error.total(), 1.0);
        assert_eq!(measured_rms_evm(reference, error), Some(20.0));
        assert_eq!(rms_evm_percent(25.0, 1.0), Some(20.0));
    }
}
