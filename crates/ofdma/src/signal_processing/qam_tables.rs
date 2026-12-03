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

struct CompiledGrid {
    decision_boundaries: &'static [DecisionBoundary],
}

/// Retrieves merged nearest-symbol lines for a supported upstream mapping.
/// # Arguments
/// * `order` - Physical number of reference symbols.
/// # Returns
/// Static unit-reference boundaries, or None for an unsupported order.
pub fn qam_decision_boundaries(order: u16) -> Option<&'static [DecisionBoundary]> {
    GRIDS
        .iter()
        .find(|(size, _)| *size == order)
        .map(|(_, grid)| grid.decision_boundaries)
}
include!(concat!(env!("OUT_DIR"), "/qam_tables.rs"));

#[path = "qam_small_tables.rs"]
mod small_tables;
use small_tables::{QAM32, QAM8};

pub(super) fn coordinates(bits: u8) -> Option<&'static [[i16; 2]]> {
    match bits {
        3 => Some(&QAM8),
        5 => Some(&QAM32),
        _ => TABLES
            .iter()
            .find(|(loading, _)| *loading == bits)
            .map(|(_, points)| *points),
    }
}
