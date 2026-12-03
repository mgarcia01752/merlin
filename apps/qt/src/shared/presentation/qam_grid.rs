/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Project each distinct mapper reference once; samples remain immutable.
use merlin::downstream::DecisionBoundary;
use serde_json::{json, Value};

/// The bounded pan policy permits a viewport overlapping the fitted square by
/// even a sliver during anchored zoom. Three fitted half-extents cover its far edge.
const REACHABLE_HALF_EXTENTS: f64 = 3.0;

/// Projects the distinct nominal references of one observation into its scatter coordinates.
/// # Arguments
/// * `references` - Actual modulation orders and positive nominal amplitudes.
/// * `extent` - Symmetric physical I/Q half-span used for the samples.
/// * `lookup` - Direction-specific mapper geometry.
/// # Returns
/// Selectable compact segment lists in screen fractions, with positive Q upwards.
pub(crate) fn grids(
    references: impl IntoIterator<Item = (u16, f64)>,
    extent: f64,
    lookup: fn(u16) -> Option<&'static [DecisionBoundary]>,
) -> Value {
    if !extent.is_finite() || extent <= 0.0 {
        return Value::Array(Vec::new());
    }
    let mut unique = Vec::new();
    let mut result = Vec::new();
    for (order, amplitude) in references {
        if !amplitude.is_finite() || amplitude <= 0.0 || unique.contains(&(order, amplitude)) {
            continue;
        }
        let Some(boundaries) = lookup(order) else {
            continue;
        };
        unique.push((order, amplitude));
        let bound = REACHABLE_HALF_EXTENTS * extent / amplitude;
        let segments: Vec<_> = boundaries
            .iter()
            .filter_map(|line| {
                let [a, b] = line.clipped([-bound; 2], [bound; 2])?;
                let project = |point: [f64; 2]| {
                    let scale = (amplitude / extent) * super::constants::SCATTER_AXIS_CENTER;
                    [
                        super::constants::SCATTER_AXIS_CENTER + point[0] * scale,
                        super::constants::SCATTER_AXIS_CENTER - point[1] * scale,
                    ]
                };
                let [x1, y1] = project(a);
                let [x2, y2] = project(b);
                Some([x1, y1, x2, y2])
            })
            .collect();
        let label = if amplitude == 1.0 {
            format!("{order}-point")
        } else {
            format!("{order}-point · gain {amplitude:.3}")
        };
        result
            .push(json!({"order":order, "amplitude":amplitude, "label":label,"segments":segments}));
    }
    Value::Array(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_mapper_thresholds_follow_the_scatter_coordinates() {
        let extent = 3.0;
        let gain = 2.0;
        let references = [(16, gain), (16, gain), (4, 1.0)];
        let result = grids(
            references,
            extent,
            merlin::downstream::qam_decision_boundaries,
        );
        assert_eq!(result.as_array().unwrap().len(), 2);
        let lines = result[0]["segments"].as_array().unwrap();
        assert_eq!(lines.len(), 6);
        // In 16-QAM the midpoint between the outer two I or Q levels is 2/sqrt(10).
        let offset = gain * 2.0 / 10_f64.sqrt() / (2.0 * extent);
        for (axis, expected) in [(0, 0.5 + offset), (1, 0.5 - offset)] {
            assert!(lines
                .iter()
                .any(
                    |line| (line[axis].as_f64().unwrap() - expected).abs() < 1e-12
                        && line[axis] == line[axis + 2]
                ));
        }
        assert!(
            grids(references, 0.0, merlin::downstream::qam_decision_boundaries)
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
}
