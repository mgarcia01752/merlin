/*
 * Copyright 2026 RAVEN contributors
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local crate ownership and shared DSP/FEC imports.
 * Adapted from MERLIN crates/ofdm/build/qam_tables.rs at
 * 096d5a476194d4f2e016863d723b225257bb6037.
 * Modifications: upstream orders only, integer-coordinate output and local paths.
 */
//! Compile selected preserved resources; malformed source data fails the build.
// Use the pinned, licensed geometry compiler on this PHY's own mapper tables.
#[clippy::msrv = "1.85"] // This pinned source retains its upstream minimum Rust version.
#[path = "../../third-party/raven/pnm/crates/core/build/qam_boundaries.rs"]
mod qam_boundaries;
#[path = "../ofdm/build/qam_footprint.rs"]
mod qam_footprint;

#[path = "src/signal_processing/qam_small_tables.rs"]
mod small_tables;
use merlin_dsp::types::qam::LatticePoint;
use std::{collections::BTreeSet, env, fmt::Write, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("../ofdm/resources/qam-table");
    println!("cargo:rerun-if-changed=../ofdm/resources/qam-table");
    let mut output = String::from("const TABLES: &[(BitsPerSymbol, &[LatticePoint])] = &[\n");
    let mut grids = String::from("static GRIDS: &[(ConstellationOrder, CompiledGrid)] = &[\n");
    for (bits, energy) in [
        (1, 1),
        (2, 2),
        (4, 10),
        (6, 42),
        (7, 82),
        (8, 170),
        (9, 330),
        (10, 682),
        (11, 1322),
        (12, 2730),
    ] {
        let order = 1_usize << bits;
        let raw = fs::read_to_string(root.join(format!("{order}QAM_table.txt"))).unwrap();
        let points: Vec<LatticePoint> = raw
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let values: Vec<_> = line
                    .split_whitespace()
                    .map(|value| value.parse::<i16>().unwrap())
                    .collect();
                assert_eq!(values.len(), 2);
                [values[0], values[1]]
            })
            .collect();
        assert_eq!(points.len(), order);
        assert_eq!(points.iter().collect::<BTreeSet<_>>().len(), order);
        assert_eq!(
            points
                .iter()
                .map(|[i, q]| i64::from(*i).pow(2) + i64::from(*q).pow(2))
                .sum::<i64>(),
            energy * order as i64
        );
        append_grid(&mut grids, &points, energy);
        writeln!(output, "({bits}, &[").unwrap();
        let permutation: Vec<_> = match bits {
            1 => vec![1, 0],
            2 => vec![1, 3, 0, 2],
            _ => (0..order).collect(),
        };
        for index in permutation {
            writeln!(output, "{:?},", points[index]).unwrap();
        }
        output.push_str("]),\n");
    }
    output.push_str("];\n");
    // These two mappings have dedicated I20 coordinate tables in the mapper.
    for points in [&small_tables::QAM8[..], &small_tables::QAM32[..]] {
        let energy = points
            .iter()
            .map(|[i, q]| i64::from(*i).pow(2) + i64::from(*q).pow(2))
            .sum::<i64>()
            / points.len() as i64;
        append_grid(&mut grids, points, energy);
    }
    grids.push_str("];\n");
    output.push_str(&grids);
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("qam_tables.rs"),
        output,
    )
    .unwrap();
}

fn append_grid(output: &mut String, points: &[LatticePoint], mean_energy: i64) {
    let sites: Vec<_> = points.iter().map(|&[i, q]| (i, q)).collect();
    writeln!(output, "({}, CompiledGrid {{", sites.len()).unwrap();
    let scale = (mean_energy as f64).sqrt().recip();
    qam_footprint::write_regions(&sites, scale, output);
    qam_boundaries::write_boundaries(&sites, scale, output);
    output.push_str("}),\n");
}
