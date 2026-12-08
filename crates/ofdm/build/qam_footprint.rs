/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Derive compact display strips from the mapper's actual integer lattice.
use merlin_dsp::types::qam::{LatticeSite, QamScaleFactor};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// Emits the occupied row spans in the same unit plane as the Voronoi edges.
/// # Arguments
/// * `sites`, `scale` - Original integer mapper sites and their normalization.
/// * `output` - Generated fields of the direction's static reference record.
/// # Panics
/// Degenerate point tables with no distinct axis coordinates are invalid.
pub(super) fn write_regions(sites: &[LatticeSite], scale: QamScaleFactor, output: &mut String) {
    let mut rows = BTreeMap::<i16, (i16, i16)>::new();
    let mut columns = BTreeSet::new();
    for &(i, q) in sites {
        columns.insert(i);
        let span = rows.entry(q).or_insert((i, i));
        span.0 = span.0.min(i);
        span.1 = span.1.max(i);
    }
    let spacing = |levels: Vec<i16>| levels.windows(2).map(|pair| pair[1] - pair[0]).min();
    let step_i = spacing(columns.into_iter().collect()).expect("distinct I levels");
    // A BPSK row has no Q spacing. Use its I spacing for a square display cell.
    let step_q = spacing(rows.keys().copied().collect()).unwrap_or(step_i);
    let mut strips: Vec<(i16, i16, i16, i16)> = Vec::new();
    for (q, (left, right)) in rows {
        if let Some(last) = strips.last_mut() {
            if (last.0, last.1) == (left, right) && last.3 + step_q == q {
                last.3 = q;
                continue;
            }
        }
        strips.push((left, right, q, q));
    }
    let half_i = f64::from(step_i) / 2.0;
    let half_q = f64::from(step_q) / 2.0;
    output.push_str("display_regions: &[\n");
    for (left, right, bottom, top) in strips {
        let x_min = f64::from(left) - half_i;
        let y_min = f64::from(bottom) - half_q;
        let x_max = f64::from(right) + half_i;
        let y_max = f64::from(top) + half_q;
        // Keep lattice coordinates and the mapper's scale visible in generated source.
        if scale == 1.0 {
            writeln!(output, "[[{x_min:?}, {y_min:?}], [{x_max:?}, {y_max:?}]],").unwrap();
        } else {
            writeln!(output, "[[{x_min:?} * {scale:?}, {y_min:?} * {scale:?}], [{x_max:?} * {scale:?}, {y_max:?} * {scale:?}]],").unwrap();
        }
    }
    output.push_str("],\n");
}
