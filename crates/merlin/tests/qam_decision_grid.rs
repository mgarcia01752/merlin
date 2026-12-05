/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Verify compiled decision geometry against independent distances to every actual mapper site.
#![cfg(all(feature = "downstream", feature = "upstream"))]
use merlin::{
    common::qam::{ConstellationOrder, IqPair},
    downstream, upstream,
};

fn verify_grid(order: ConstellationOrder, grid: &[downstream::DecisionBoundary], sites: &[IqPair]) {
    let side = order.isqrt();
    if side * side == order {
        assert_eq!(grid.len(), usize::from(2 * (side - 1)), "square {order}");
    } else if order == 2 {
        assert_eq!(grid.len(), 1);
    } else {
        assert!(
            grid.iter()
                .any(|edge| edge.direction.iter().all(|&v| v != 0.0)),
            "missing diagonals for {order}"
        );
    }
    for edge in grid {
        let [a, b] = edge
            .clipped([-3.0; 2], [3.0; 2])
            .expect("edge meets full constellation view");
        for fraction in [0.17, 0.49, 0.81] {
            let i = a[0] + fraction * (b[0] - a[0]);
            let q = a[1] + fraction * (b[1] - a[1]);
            let mut first = f64::INFINITY;
            let mut second = f64::INFINITY;
            for &[x, y] in sites {
                let distance = (i - x).powi(2) + (q - y).powi(2);
                if distance < first {
                    second = first;
                    first = distance;
                } else if distance < second {
                    second = distance;
                }
            }
            assert!(
                (first - second).abs() < 1e-11,
                "{order} at [{i},{q}] squared distances {first} {second}"
            );
        }
    }
}

#[test]
fn downstream_edges_match_mapper_and_exclude_upstream_only_loadings() {
    for order in [
        2_u16, 4, 16, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384,
    ] {
        let sites = (0..order)
            .map(|label| {
                docsis_ofdm_fec::signal_processing::modulation::qam::map_symbol(order, label)
                    .unwrap()
            })
            .collect::<Vec<_>>();
        verify_grid(
            order,
            downstream::qam_decision_boundaries(order).unwrap(),
            &sites,
        );
    }
    assert!(downstream::qam_decision_boundaries(8).is_none());
    assert!(downstream::qam_decision_boundaries(32).is_none());
}

#[test]
fn upstream_edges_match_actual_table_54_reference_scaling() {
    for bits in 1..=12 {
        let order = 1_u16 << bits;
        let sites = (0..order)
            .map(|label| {
                let p = docsis_ofdma::signal_processing::map_symbol(bits, label).unwrap();
                [p.re, p.im]
            })
            .collect::<Vec<_>>();
        verify_grid(
            order,
            upstream::qam_decision_boundaries(order).unwrap(),
            &sites,
        );
    }
    assert!(upstream::qam_decision_boundaries(8192).is_none());
}

#[test]
fn display_grid_is_symmetric_and_stops_at_occupied_cross_cells() {
    // Normalized 32-cross-QAM has extrema 5/sqrt(20) and its four corner sites are absent.
    let scale = 20_f64.sqrt().recip();
    let grid = upstream::qam_display_segments(32).unwrap();
    for &[a, b] in &grid {
        for [x, y] in [a, b] {
            assert!(x.abs().max(y.abs()) <= 6.0 * scale + 1e-12);
            assert!(x.abs().min(y.abs()) <= 4.0 * scale + 1e-12);
        }
        let flipped =
            |p: [f64; 2], q: [f64; 2]| (p[0] + q[0]).abs() < 1e-12 && (p[1] + q[1]).abs() < 1e-12;
        assert!(grid
            .iter()
            .any(|&[c, d]| (flipped(a, c) && flipped(b, d)) || (flipped(a, d) && flipped(b, c))));
    }
    for order in [4, 16, 64, 128, 256, 512, 1024, 2048, 4096] {
        assert_eq!(
            downstream::qam_display_segments(order),
            upstream::qam_display_segments(order)
        );
    }
    assert_eq!(downstream::qam_display_segments(16384).unwrap().len(), 254);
    assert!(downstream::qam_display_segments(32).is_none());
    assert!(upstream::qam_display_segments(8)
        .unwrap()
        .iter()
        .any(|[a, b]| a[0] != b[0] && a[1] != b[1]));
}
