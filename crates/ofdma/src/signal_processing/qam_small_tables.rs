/*
 * Copyright 2026 MORGANA contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local crate ownership and shared DSP/FEC imports.
 * Embedded larger tables retain preserved PyPNM Apache LICENSE/NOTICE under
 * ../ofdm/resources/qam-table; see its provenance.json for source/hashes.
 */
// Independently transcribed PHY I20 Figure 101, p198 (not rectangular Gray QAM).
pub(crate) const QAM8: [[i16; 2]; 8] = [
    [1, -3],
    [-1, -1],
    [3, -1],
    [1, 1],
    [-3, -3],
    [-3, 1],
    [3, 3],
    [-1, 3],
];

// Independently transcribed Figure 103, p198, including the four missing corners.
pub(crate) const QAM32: [[i16; 2]; 32] = [
    [3, 5],
    [5, 3],
    [1, 5],
    [5, 1],
    [1, 3],
    [3, 3],
    [1, 1],
    [3, 1],
    [3, -5],
    [5, -3],
    [1, -5],
    [5, -1],
    [1, -3],
    [3, -3],
    [1, -1],
    [3, -1],
    [-3, 5],
    [-5, 3],
    [-1, 5],
    [-5, 1],
    [-1, 3],
    [-3, 3],
    [-1, 1],
    [-3, 1],
    [-3, -5],
    [-5, -3],
    [-1, -5],
    [-5, -1],
    [-1, -3],
    [-3, -3],
    [-1, -1],
    [-3, -1],
];
