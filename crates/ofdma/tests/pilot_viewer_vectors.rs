/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Independent figure coordinates and public pilot-viewer observations.
mod common;
use docsis_ofdma::{
    api::{
        BasicOfdmaConfiguration, ConfigurationDocument, ExperimentConfig, ExperimentOptions,
        Numerology, PilotPatternDetail, PilotPatternMode, PilotPatternRole, ResourceGridRequest,
        Simulation,
    },
    resources::{role, CellRole},
};

const SCHEDULED_IUC: u8 = 5;
const ADVERTISED_ONLY_IUC: u8 = 13;
const BASIC_25: &[u8] = include_bytes!("../../../examples/cli/upstream/basic-mixed-25khz.json");
const BASIC_50: &[u8] = include_bytes!("../../../examples/cli/upstream/basic-mixed-50khz.json");
const CANONICAL_25: &[u8] =
    include_bytes!("../../../examples/workbench/upstream/ideal-25khz/configuration.json");
const CANONICAL_50: &[u8] =
    include_bytes!("../../../examples/workbench/upstream/ideal-50khz/configuration.json");

// I20 Figs 39–42, PDF pp103–105. Each string is one symbol column read
// from the printed top row to the bottom. P denotes a known pilot in both
// body and edge, E an additional edge-only known pilot. The figures leave
// the carrier direction unlabeled. MERLIN maps first printed row to slot
// offset zero; see pilot-pattern-evidence.md for the independent scope.
/// Encodes the expected pilot columns and roles from a reference pattern figure.
struct Figure {
    pattern: u8,
    width: usize,
    boosted: bool,
    columns: &'static [(usize, &'static str)],
}

const FIGURES: &[Figure] = &[
    Figure {
        pattern: 1,
        width: 8,
        boosted: false,
        columns: &[(0, "P......E"), (2, "P......E")],
    },
    Figure {
        pattern: 2,
        width: 8,
        boosted: false,
        columns: &[(0, "P...P..E"), (2, "P...P..E")],
    },
    Figure {
        pattern: 3,
        width: 8,
        boosted: false,
        columns: &[(0, "P.P.P.PE"), (2, "P.P.P.PE")],
    },
    Figure {
        pattern: 4,
        width: 8,
        boosted: false,
        columns: &[(0, "PPPPPPPP"), (2, "PPPPPPPP")],
    },
    Figure {
        pattern: 5,
        width: 8,
        boosted: true,
        columns: &[(0, "P......."), (2, ".......E")],
    },
    Figure {
        pattern: 6,
        width: 8,
        boosted: true,
        columns: &[(0, "P......."), (2, ".......E"), (3, "....P...")],
    },
    Figure {
        pattern: 7,
        width: 8,
        boosted: true,
        columns: &[
            (0, "P......."),
            (1, "..P....."),
            (2, ".......E"),
            (3, "....P..."),
            (4, "......P."),
        ],
    },
    Figure {
        pattern: 8,
        width: 16,
        boosted: false,
        columns: &[(0, "P..............E"), (2, "P..............E")],
    },
    Figure {
        pattern: 9,
        width: 16,
        boosted: false,
        columns: &[(0, "P.......P......E"), (2, "P.......P......E")],
    },
    Figure {
        pattern: 10,
        width: 16,
        boosted: false,
        columns: &[(0, "P...P...P...P..E"), (2, "P...P...P...P..E")],
    },
    Figure {
        pattern: 11,
        width: 16,
        boosted: false,
        columns: &[(0, "P.P.P.P.P.P.P.PE"), (2, "P.P.P.P.P.P.P.PE")],
    },
    Figure {
        pattern: 12,
        width: 16,
        boosted: true,
        columns: &[(0, "P..............."), (2, "...............E")],
    },
    Figure {
        pattern: 13,
        width: 16,
        boosted: true,
        columns: &[
            (0, "P..............."),
            (2, "...............E"),
            (3, "........P......."),
        ],
    },
    Figure {
        pattern: 14,
        width: 16,
        boosted: true,
        columns: &[
            (0, "P..............."),
            (1, "....P..........."),
            (2, "...............E"),
            (3, "........P......."),
            (4, "............P..."),
        ],
    },
];

fn figure_session(figure: &Figure, frame_symbols: usize) -> (Simulation, usize) {
    // These examples begin with contiguous, positive-loading slots at the
    // literal 25/50 kHz bin origins. Assign the figure's ID to every
    // nonzero group of every IUC, preserving the channel-wide pilot family.
    let (source, first_bin) = if figure.width == 8 {
        (CANONICAL_50, 128)
    } else {
        (CANONICAL_25, 256)
    };
    let mut document = ConfigurationDocument::from_json(source).unwrap();
    let channel = &mut document.presets[0].channel;
    channel.frame_symbols = frame_symbols;
    for burst in &mut channel.bursts {
        for group in burst.data_profile.iter_mut().flatten() {
            if group.modulation_index != 0 {
                group.pilot_pattern = figure.pattern;
            }
        }
    }
    let mut session = Simulation::new(ExperimentOptions::default()).unwrap();
    session.configure_document(document).unwrap();
    (session, first_bin)
}

#[test]
fn every_printed_ordinary_data_mask_has_the_independent_known_and_complementary_positions() {
    // K and the two P31 complementary columns, converted once to zero-based
    // symbol indices. The last row verifies the data-only extension for K
    // above the last illustrated symbols, without generating a periodic mask.
    const EIGHT_CARRIER_CASES: &[(usize, usize, usize)] =
        &[(6, 3, 5), (7, 4, 6), (8, 5, 7), (16, 13, 15), (36, 13, 15)];
    const SIXTEEN_CARRIER_CASES: &[(usize, usize, usize)] =
        &[(6, 3, 5), (7, 4, 6), (8, 5, 7), (9, 6, 8), (18, 6, 8)];
    for figure in FIGURES {
        let frame_cases = if figure.width == 8 {
            EIGHT_CARRIER_CASES
        } else {
            SIXTEEN_CARRIER_CASES
        };
        for &(frame_symbols, early_complement, late_complement) in frame_cases {
            let (session, first_bin) = figure_session(figure, frame_symbols);
            for edge in [false, true] {
                let slot_first = if edge {
                    first_bin
                } else {
                    first_bin + figure.width
                };
                let request = ResourceGridRequest {
                    symbol_count: frame_symbols,
                    first_carrier: slot_first,
                    carrier_count: figure.width,
                    ..Default::default()
                };
                let view = session
                    .pilot_pattern(SCHEDULED_IUC, PilotPatternMode::Scheduled, request)
                    .unwrap();
                assert_eq!(view.cells.len(), frame_symbols * figure.width);
                let mut expected = vec![vec![CellRole::Data; figure.width]; frame_symbols];
                for &(symbol, rows) in figure.columns {
                    assert_eq!(rows.len(), figure.width);
                    for (offset, mark) in rows.bytes().enumerate() {
                        if mark == b'P' || (edge && mark == b'E') {
                            expected[symbol][offset] = CellRole::KnownPilot;
                        }
                    }
                }
                let first_row = 0;
                let last_row = figure.width - 1;
                expected[early_complement][first_row] = CellRole::Complementary;
                if !figure.boosted {
                    expected[late_complement][first_row] = CellRole::Complementary;
                }
                if edge {
                    expected[late_complement][last_row] = CellRole::Complementary;
                    if !figure.boosted {
                        expected[early_complement][last_row] = CellRole::Complementary;
                    }
                }
                for (symbol, rows) in expected.iter().enumerate() {
                    for (offset, expected_role) in rows.iter().enumerate() {
                        assert_eq!(
                            role(figure.pattern, frame_symbols, symbol, offset, edge).unwrap().0,
                            *expected_role,
                            "pattern {}, K={frame_symbols}, edge={edge}, symbol={symbol}, row={offset}",
                            figure.pattern
                        );
                        let cell = &view.cells[symbol * figure.width + offset];
                        assert_eq!(cell.frame_symbol, symbol);
                        assert_eq!(cell.physical_carrier, slot_first + offset);
                        let detail = cell.detail.as_ref().unwrap();
                        assert_eq!(detail.edge, Some(edge));
                        let projected_role = match expected_role {
                            CellRole::Data => PilotPatternRole::Data,
                            CellRole::KnownPilot => PilotPatternRole::KnownPilot,
                            CellRole::Complementary => PilotPatternRole::Complementary,
                        };
                        assert_eq!(detail.role, projected_role, "pattern {}", figure.pattern);
                    }
                }
            }
        }
    }
}

fn basic_session(bytes: &[u8]) -> Simulation {
    let basic = BasicOfdmaConfiguration::from_json(bytes).unwrap();
    let mut session = Simulation::new(basic.options().clone()).unwrap();
    session.configure_basic(basic).unwrap();
    session
}

fn exact(
    session: &Simulation,
    iuc: docsis_ofdma::api::IntervalUsageCode,
    mode: PilotPatternMode,
    symbol: usize,
    carrier: usize,
) -> PilotPatternDetail {
    let request = ResourceGridRequest {
        first_symbol: symbol,
        symbol_count: 1,
        first_carrier: carrier,
        carrier_count: 1,
        max_cells: 1,
        ..Default::default()
    };
    let result = session.pilot_pattern(iuc, mode, request).unwrap();
    assert_eq!(result.cells.len(), 1);
    let cell = result.cells.into_iter().next().unwrap();
    assert_eq!(
        (cell.frame_symbol, cell.physical_carrier, cell.carrier_count),
        (symbol, carrier, 1)
    );
    cell.detail.expect("an exact single carrier has metadata")
}

#[test]
fn mixed_projects_match_literal_physical_bins_pattern_groups_holes_and_unscheduled_selection() {
    use PilotPatternMode::{Configured, Scheduled};
    use PilotPatternRole::{Complementary, Data, Excluded, KnownPilot, Unused};

    // Literal physical endpoints from the separately authored Basic geometry vectors.
    // (first active carrier, last carrier of first slot, first excluded, first unused,
    // first group-1 bin, group-1 mid-row P, and first bin of group 2).
    let cases = [
        (BASIC_50, 74, 81, 154, 370, 170, 174, 250, 1, 2),
        (BASIC_25, 148, 163, 308, 740, 340, 348, 500, 8, 9),
    ];
    for (
        source,
        first,
        last,
        excluded,
        unused,
        second_group,
        middle_pilot,
        third_group,
        base_pattern,
        override_pattern,
    ) in cases
    {
        let session = basic_session(source);
        for (symbol, expected_role) in [
            (0, KnownPilot),
            (1, Data),
            (2, KnownPilot),
            (3, Complementary),
            (5, Complementary),
        ] {
            for physical in [first, last] {
                for mode in [Configured, Scheduled] {
                    let cell = exact(&session, SCHEDULED_IUC, mode, symbol, physical);
                    assert_eq!(cell.role, expected_role);
                    assert_eq!(cell.minislot_index, Some(0));
                    assert_eq!(cell.modulation_group, Some(0));
                    assert_eq!(cell.pilot_pattern, Some(base_pattern));
                    assert_eq!(cell.configured_data_loading, Some(4));
                    assert_eq!(cell.edge, Some(true));
                    assert_eq!(cell.grant_id.is_some(), mode == Scheduled);
                }
            }
        }
        assert_eq!(
            exact(&session, SCHEDULED_IUC, Scheduled, 0, first).frequency_hz,
            Some(58_000_000)
        );
        for mode in [Configured, Scheduled] {
            assert_eq!(
                exact(&session, SCHEDULED_IUC, mode, 0, excluded).role,
                Excluded
            );
            assert_eq!(exact(&session, SCHEDULED_IUC, mode, 0, unused).role, Unused);
            let edge = exact(&session, SCHEDULED_IUC, mode, 0, second_group);
            assert_eq!(edge.edge, Some(true));
            assert_eq!(edge.frequency_hz, Some(62_800_000));
            let middle = exact(&session, SCHEDULED_IUC, mode, 2, middle_pilot);
            assert_eq!(middle.role, KnownPilot);
            assert_eq!(middle.configured_data_loading, Some(6));
            assert_eq!(middle.modulation_group, Some(1));
            assert_eq!(middle.pilot_pattern, Some(override_pattern));
            let next_group = exact(&session, SCHEDULED_IUC, mode, 0, third_group);
            assert_eq!(next_group.modulation_group, Some(2));
            assert_eq!(next_group.edge, Some(false));
        }
        let other = exact(&session, ADVERTISED_ONLY_IUC, Configured, 2, middle_pilot);
        assert_eq!(other.role, Data);
        assert_eq!(other.grant_id, None);
        assert_eq!(other.configured_data_loading, Some(2));
        assert_eq!(other.modulation_group, Some(0));
        assert_eq!(other.pilot_pattern, Some(base_pattern));
        assert!(session
            .pilot_pattern(
                ADVERTISED_ONLY_IUC,
                Scheduled,
                ResourceGridRequest::default()
            )
            .is_err());
        assert_eq!(
            exact(&session, SCHEDULED_IUC, Scheduled, 2, middle_pilot).role,
            KnownPilot
        );
    }
}

#[test]
fn zero_loading_sparse_grant_edges_and_a_missing_rf_origin_stay_distinguishable() {
    use PilotPatternMode::{Configured, Scheduled};
    use PilotPatternRole::{Data, KnownPilot, Unallocated, ZeroLoaded};

    let mut document = ConfigurationDocument::from_json(CANONICAL_25).unwrap();
    // The ideal 25 kHz project has 16 carriers per slot, beginning at bin 256.
    // Slots 4 and 5 are zero. Grant slot 1 starts in a configured body,
    // while slot 6 follows a zero-valued interval in the full profile.
    document.simulation.minislots = vec![1, 4, 6];
    // Build a second synthetic configuration with physical bins only. A
    // prepared UCD retains its RF origin even when passed as a typed value.
    const QAM16_BITS: u8 = 4;
    const FIRST_25_KHZ_PATTERN: u8 = 8;
    const SYNTHETIC_FRAMES: usize = 1;
    const SYNTHETIC_MINISLOTS: usize = 8;
    let raw = common::configuration(
        Numerology::Khz25,
        QAM16_BITS,
        FIRST_25_KHZ_PATTERN,
        SYNTHETIC_FRAMES,
        SYNTHETIC_MINISLOTS,
    );
    let (canonical, options) = document.prepare().unwrap();
    let mut typed_session = Simulation::new(options).unwrap();
    typed_session
        .configure(ExperimentConfig::new(raw, canonical.source_seed, canonical.receiver).unwrap())
        .unwrap();
    let mut session = Simulation::new(ExperimentOptions::default()).unwrap();
    session.configure_document(document).unwrap();
    let ungranted = exact(&session, SCHEDULED_IUC, Scheduled, 0, 256);
    assert_eq!(ungranted.role, Unallocated);
    assert_eq!(ungranted.grant_id, None);
    let body_end = exact(&session, SCHEDULED_IUC, Configured, 2, 287);
    assert_eq!((body_end.role, body_end.edge), (Data, Some(false)));
    let edge_end = exact(&session, SCHEDULED_IUC, Scheduled, 2, 287);
    assert_eq!((edge_end.role, edge_end.edge), (KnownPilot, Some(true)));
    for mode in [Configured, Scheduled] {
        let zero = exact(&session, SCHEDULED_IUC, mode, 2, 320);
        assert_eq!(zero.role, ZeroLoaded);
        assert_eq!(zero.configured_data_loading, Some(0));
        let after_zero = exact(&session, SCHEDULED_IUC, mode, 2, 367);
        assert_eq!((after_zero.role, after_zero.edge), (KnownPilot, Some(true)));
        let no_rf = exact(&typed_session, SCHEDULED_IUC, mode, 2, 128);
        assert_eq!(no_rf.role, KnownPilot);
        assert_eq!(no_rf.frequency_hz, None);
    }
}

#[test]
fn full_fft_aggregation_bounds_output_and_recovers_the_independent_unaggregated_counts() {
    const MAX_OUTPUT_BINS: usize = 48;
    const FIRST_SYMBOL: usize = 0;
    for (source, fft_bins) in [(BASIC_25, 4096), (BASIC_50, 2048)] {
        let session = basic_session(source);
        let full = ResourceGridRequest {
            first_symbol: FIRST_SYMBOL,
            symbol_count: 0,
            carrier_count: 0,
            max_cells: MAX_OUTPUT_BINS,
            ..Default::default()
        };
        let view = session
            .pilot_pattern(ADVERTISED_ONLY_IUC, PilotPatternMode::Configured, full)
            .unwrap();
        assert!(view.cells.len() <= MAX_OUTPUT_BINS);
        let first_symbol = view
            .cells
            .iter()
            .filter(|bin| bin.frame_symbol == FIRST_SYMBOL);
        let mut next_bin = 0;
        let mut known_count = 0;
        for bin in first_symbol {
            assert_eq!(bin.physical_carrier, next_bin);
            assert!(bin.carrier_count > 1 && bin.detail.is_none());
            next_bin += bin.carrier_count;
            known_count += bin.counts.known_pilot;
        }
        assert_eq!(next_bin, fft_bins);
        // Uniform IUC 13 has 56 nonzero slots in three separate physical runs.
        // Fig 39 pattern 1 / Fig 41 pattern 8: one P in the first column of
        // every slot, plus one at the opposite end of each of the three edges.
        assert_eq!(known_count, 59);
        for bad in [
            ResourceGridRequest {
                first_carrier: fft_bins,
                ..full
            },
            ResourceGridRequest {
                first_symbol: 6,
                ..full
            },
            ResourceGridRequest {
                frame_index: 1,
                ..full
            },
            ResourceGridRequest {
                max_cells: 0,
                ..full
            },
        ] {
            assert!(session
                .pilot_pattern(ADVERTISED_ONLY_IUC, PilotPatternMode::Configured, bad)
                .is_err());
        }
    }
}
