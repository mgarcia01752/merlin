/*
 * Copyright 2026 MORGANA contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local crate ownership and shared DSP/FEC imports.
 */
//! Explicit finite ReferenceVariance MaxLog; not measured noise or field RxMER.
use super::{qam::normalized_point, qam_tables::coordinates, reference_energy};
use crate::{error::invalid, types::Iq, PhyResult};

/// Existing max-log confidence clipping policy, shared with actual soft-view metadata.
pub(crate) const MAX_LOG_LLR_MAGNITUDE: f64 = 50.0;

/// Bounds the distance evaluations and minimum comparisons used by the label reduction.
///
/// Each of the M leaves computes a distance. Each of M−1 pairs updates the two
/// bit-class minima. All pairs except the root also produce a parent minimum.
pub(crate) fn max_log_work(bits: merlin_dsp::types::qam::BitsPerSymbol) -> usize {
    let labels = 1_usize << bits;
    let pairs = labels - 1;
    labels + 2 * pairs + (pairs - 1)
}

/// Computes ordered finite natural-log P(0)/P(1) metrics for one received cell.
///
/// `value=None` is an unavailable cell and returns exactly `bits` erasures.
/// `variance` is complex reference-plane error power after role gain removal.
/// Returns MSB-first metrics clamped to ±50; rejects invalid/nonfinite arithmetic.
/// Work is bounded by the constellation size and the binary label reduction.
pub fn max_log(
    bits: merlin_dsp::types::qam::BitsPerSymbol,
    value: Option<Iq>,
    variance: f64,
) -> PhyResult<Vec<f64>> {
    let scale = reference_energy(bits)?.sqrt().recip();
    if !variance.is_finite() || variance <= 0.0 || !variance.recip().is_finite() {
        return Err(invalid("demapping.variance"));
    }
    let Some(value) = value else {
        return Ok(vec![0.0; bits as usize]);
    };
    if !value.is_finite() {
        return Err(invalid("demapping.iq"));
    }
    // Source tables are in binary label order, including irregular cross QAM.
    let table = coordinates(bits).ok_or(crate::PhyError::Unsupported { field: "qam.table" })?;
    let mut distances = Vec::with_capacity(table.len());
    for &coordinates in table {
        let point = normalized_point(coordinates, scale);
        let distance = (value - point).power();
        if !distance.is_finite() {
            return Err(invalid("demapping.distance"));
        }
        distances.push(distance);
    }

    let mut metrics = vec![0.0; usize::from(bits)];
    let mut width = distances.len();
    for metric in metrics.iter_mut().rev() {
        // At this level, adjacent entries represent the 0/1 halves of one
        // label group. Each entry already includes every less significant bit.
        let mut zero = f64::INFINITY;
        let mut one = f64::INFINITY;
        for pair in 0..width / 2 {
            let left = distances[2 * pair];
            let right = distances[2 * pair + 1];
            zero = zero.min(left);
            one = one.min(right);
            if width > 2 {
                distances[pair] = left.min(right);
            }
        }
        let llr = (one - zero) / variance;
        if !llr.is_finite() {
            return Err(invalid("demapping.metric"));
        }
        *metric = llr.clamp(-MAX_LOG_LLR_MAGNITUDE, MAX_LOG_LLR_MAGNITUDE);
        width /= 2;
    }
    Ok(metrics)
}
