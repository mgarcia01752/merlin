/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Whole-run counters updated only from completed matched cells and actual decoder decisions.
use super::{IucFecStatistics, MatchedMer};
use crate::{
    receiver::DecodedWord,
    resources::{Cell, CellRole},
    types::Iq,
};
use merlin_api::{
    retention_support::{capacity_bytes, sum, RetainedPayload},
    RetainedFootprint,
};

/// Pools matched reference and error contributions for one carrier and counts complementary pairs.
#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct CarrierEnergy {
    pub matched: MatchedMer,
    pub complementary_pairs: usize,
    pub energy_overflow: bool,
}

/// Keeps per-carrier accumulations, matched-pair totals and FEC outcomes for IUC inspection.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct PerformanceStore {
    pub(super) carriers: Vec<CarrierEnergy>,
    pub(super) matched_pairs: merlin_dsp::types::qam::MatchedPairCount,
    pub(super) fec: IucFecStatistics,
}

impl PerformanceStore {
    pub(crate) fn new(carriers: usize, iteration_limit: usize) -> Self {
        Self {
            carriers: vec![CarrierEnergy::default(); carriers],
            matched_pairs: 0,
            fec: IucFecStatistics {
                iterations_histogram: vec![0; iteration_limit + 1],
                iteration_limit,
                ..Default::default()
            },
        }
    }

    pub(crate) fn pair_count(&self) -> usize {
        self.matched_pairs
    }

    pub(crate) fn observe_pair(&mut self, cell: &Cell, ideal: Iq, equalized: Iq) {
        if let Some(carrier) = self.carriers.get_mut(cell.carrier) {
            // The normal grant metric already admitted this finite pair. A cumulative
            // sum over many grants can still overflow; the observer must not stop RX.
            if carrier.energy_overflow || carrier.matched.observe(ideal, equalized).is_err() {
                carrier.energy_overflow = true;
                carrier.matched.pairs += 1;
            }
            carrier.complementary_pairs += usize::from(cell.role == CellRole::Complementary);
            self.matched_pairs += 1;
        }
    }

    pub(crate) fn observe_word(&mut self, word: &DecodedWord, bit_errors: usize) {
        let decision = &word.decoded;
        let valid = decision.converged && decision.parity_valid && decision.shortened_zeros_valid;
        let fec = &mut self.fec;
        if !valid {
            fec.ufec += 1;
        } else if decision.hard_decision_changes > 0 {
            fec.ccw += 1;
        } else {
            fec.clean_cw += 1;
        }
        fec.total_cw += 1;
        fec.undetected_error_words += usize::from(valid && bit_errors > 0);
        fec.fill_invalid_words += usize::from(!word.information_fill_valid);
        fec.iterations_histogram[decision.iterations] += 1;
        fec.at_iteration_limit += usize::from(decision.iterations == fec.iteration_limit);
        fec.maximum_iterations = Some(fec.maximum_iterations.unwrap_or(0).max(decision.iterations));
    }
}

impl RetainedPayload for PerformanceStore {
    /// Charges exact allocated carrier/iteration capacity at preparation and after execution.
    ///
    /// # Returns
    /// Dynamic bytes of both fixed-shape vectors. All their entries are inline scalars.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        sum([
            capacity_bytes::<CarrierEnergy>(self.carriers.capacity()),
            capacity_bytes::<usize>(self.fec.iterations_histogram.capacity()),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn both_fixed_capacity_vectors_are_charged_in_the_prepared_and_executed_owner() {
        const PHYSICAL_FFT_BINS: usize = 2048;
        const TEST_DECODER_ITERATIONS: usize = 2;
        let enabled = PerformanceStore::new(PHYSICAL_FFT_BINS, TEST_DECODER_ITERATIONS);
        let fec_only = PerformanceStore::new(0, TEST_DECODER_ITERATIONS);
        let histogram_bytes = (TEST_DECODER_ITERATIONS + 1) * size_of::<usize>();
        assert_eq!(
            fec_only.retained_children().unwrap().payload_bytes,
            histogram_bytes
        );
        assert_eq!(
            enabled.retained_children().unwrap().payload_bytes,
            histogram_bytes + PHYSICAL_FFT_BINS * size_of::<CarrierEnergy>()
        );
    }
}
