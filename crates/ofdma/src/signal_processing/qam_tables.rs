/*
 * Copyright 2026 MORGANA contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local crate ownership and shared DSP/FEC imports.
 * Embedded larger tables retain preserved PyPNM Apache LICENSE/NOTICE under
 * ../ofdm/resources/qam-table; see its provenance.json for source/hashes.
 */
//! Integer source coordinates, indexed by the MSB-first cell-word label.
use merlin_dsp::qam::DecisionBoundary;

use merlin_dsp::types::qam::{
    BitsPerSymbol, ConstellationOrder, DecisionSegment, LatticePoint, MapperBounds,
};

/// Holds nearest-symbol boundaries and occupied strips for one upstream mapper.
struct CompiledGrid {
    decision_boundaries: &'static [DecisionBoundary],
    /// Normalized lower/upper corners of contiguous occupied mapper rows.
    display_regions: &'static [MapperBounds],
}

/// Retrieves merged nearest-symbol lines for a supported upstream mapping.
/// # Arguments
/// * `order` - Physical number of reference symbols.
/// # Returns
/// Static unit-reference boundaries, or None for an unsupported order.
pub fn qam_decision_boundaries(order: ConstellationOrder) -> Option<&'static [DecisionBoundary]> {
    GRIDS
        .iter()
        .find(|(size, _)| *size == order)
        .map(|(_, grid)| grid.decision_boundaries)
}
/// Looks up finite display segments inside this mapper's occupied row spans.
/// # Arguments
/// * `order` - Physical number of constellation symbols.
/// # Returns
/// Unit-reference endpoint pairs, or None for an unsupported mapping.
pub fn qam_display_segments(order: ConstellationOrder) -> Option<Vec<DecisionSegment>> {
    let grid = &GRIDS.iter().find(|(size, _)| *size == order)?.1;
    Some(merlin_dsp::qam::display_segments(
        grid.decision_boundaries,
        grid.display_regions,
    ))
}

include!(concat!(env!("OUT_DIR"), "/qam_tables.rs"));

#[path = "qam_small_tables.rs"]
mod small_tables;
use small_tables::{QAM32, QAM8};

pub(super) fn coordinates(bits: BitsPerSymbol) -> Option<&'static [LatticePoint]> {
    match bits {
        3 => Some(&QAM8),
        5 => Some(&QAM32),
        _ => TABLES
            .iter()
            .find(|(loading, _)| *loading == bits)
            .map(|(_, points)| *points),
    }
}
