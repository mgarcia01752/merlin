/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Post-reception TX-reference energy for the complete retained analyzer selection.
use super::{observer::Trace, MatchedMer, MerValue, Tap};
use crate::{error::invalid, simulation::BatchReport, PhyError, PhyResult};
use merlin_dsp::types::qam::{BitsPerSymbol, RmsEvmPercent, SelectedCellCount};
use serde::Serialize;

/// Pooled MER at one tap, before any limit on the number of plotted points.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct QamMerReading {
    /// Observation plane. The equalized reference has the transmit role gain removed.
    pub tap: Tap,
    /// Retained cells in the requested selection, including any without a reference.
    pub selected_cells: SelectedCellCount,
    /// Number of matched cells and their accumulated linear reference and error energies.
    pub matched: MatchedMer,
    /// Finite dB, perfect agreement, or unavailable when no positive reference energy exists.
    pub mer: MerValue,
    /// Pooled RMS error amplitude as a percentage of the same matched reference.
    pub rms_evm_percent: Option<RmsEvmPercent>,
}

impl QamMerReading {
    pub(super) fn from_selection(
        tap: Tap,
        selected_cells: SelectedCellCount,
        matched: MatchedMer,
    ) -> Self {
        Self {
            tap,
            selected_cells,
            mer: matched.value(),
            rms_evm_percent: merlin_dsp::qam::measured_rms_evm(
                matched.reference_sum(),
                matched.error_sum(),
            ),
            matched,
        }
    }
}

impl Trace {
    pub(super) fn accumulate_reference(
        &self,
        index: usize,
        tap: Tap,
        sum: &mut MatchedMer,
    ) -> PhyResult<()> {
        if tap == Tap::TxGrid {
            return Ok(());
        }
        let reference = self
            .tx_references
            .get(index)
            .ok_or_else(|| invalid("qam_mer.reference_history"))?;
        if let Some(ideal) = reference {
            sum.observe(*ideal, self.points[index].value)?;
        }
        Ok(())
    }
}

impl BatchReport {
    /// Calculates aggregate MER against the actual matched transmitted cells for one QAM view.
    /// # Arguments
    /// * `tap`, `loading` - Observed cell plane and optional payload bits per cell, including zero for pilots.
    /// # Returns
    /// Retained selection count, matched linear energies and their ratio in dB. No display sampling,
    /// nearest-symbol decision, LLR scaling or receiver feedback participates.
    /// # Errors
    /// Rejects non-QAM or unretained taps, inconsistent references and nonfinite energy.
    pub fn qam_mer(&self, tap: Tap, loading: Option<BitsPerSymbol>) -> PhyResult<QamMerReading> {
        if !matches!(
            tap,
            Tap::TxGrid | Tap::TxPreEq | Tap::RxFft | Tap::RxEqualized
        ) {
            return Err(invalid("qam_mer.tap"));
        }
        let trace = self.observations.trace(tap).ok_or(PhyError::Unsupported {
            field: "qam_mer.unretained_tap",
        })?;
        let mut matched = MatchedMer::default();
        let mut selected = 0;
        for (index, point) in trace.points.iter().enumerate() {
            if loading.is_none_or(|bits| point.loading == bits) {
                selected += 1;
                trace.accumulate_reference(index, tap, &mut matched)?;
            }
        }
        Ok(QamMerReading::from_selection(tap, selected, matched))
    }
}
