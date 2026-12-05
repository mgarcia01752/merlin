/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Project each distinct mapper reference once; samples remain immutable.
use merlin::common::qam::{
    ConstellationOrder, DecisionSegment, IqAmplitude, IqPair, MerDecibels, ReferenceAmplitude,
    RmsEvmPercent,
};
use serde_json::{json, Value};

/// Horizontal and vertical positions as fractions of the Qt plot, with positive Y downwards.
pub(crate) type PlotPosition = (f64, f64);

/// Projects the distinct nominal references of one observation into its scatter coordinates.
/// # Arguments
/// * `references` - Actual modulation orders and positive nominal amplitudes.
/// * `extent` - Symmetric physical I/Q half-span used for the samples.
/// * `lookup` - Direction-specific mapper geometry.
/// # Returns
/// Selectable compact segment lists in screen fractions, with positive Q upwards.
pub(crate) fn grids(
    references: impl IntoIterator<Item = (ConstellationOrder, ReferenceAmplitude)>,
    extent: IqAmplitude,
    lookup: fn(ConstellationOrder) -> Option<Vec<DecisionSegment>>,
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

        let segments: Vec<_> = boundaries
            .iter()
            .map(|&[a, b]| {
                let project = |point: IqPair| -> PlotPosition {
                    let scale = (amplitude / extent) * super::constants::SCATTER_AXIS_CENTER;
                    (
                        super::constants::SCATTER_AXIS_CENTER + point[0] * scale,
                        super::constants::SCATTER_AXIS_CENTER - point[1] * scale,
                    )
                };
                let (x1, y1) = project(a);
                let (x2, y2) = project(b);
                [x1, y1, x2, y2]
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

/// Formats matched-reference readouts supplied by either public Rust API.
/// # Arguments
/// * `db`, `perfect`, `evm` - Finite MER, zero-error state and RMS EVM percent.
/// # Returns
/// One compact overlay with explicit units and a dash for unavailable values.
pub(crate) fn metric_label(
    db: Option<MerDecibels>,
    perfect: bool,
    evm: Option<RmsEvmPercent>,
) -> String {
    let mer = match db {
        Some(value) => format!("{value:.2} dB"),
        None if perfect => "∞ dB".into(),
        None => "—".into(),
    };
    let evm = match evm {
        Some(value) if value > 0.0 && value < 0.01 => "<0.01%".into(), // Two-decimal display precision.
        Some(value) => format!("{value:.2}%"),
        None => "—".into(),
    };
    format!("Avg MER {mer} · RMS EVM {evm}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_mapper_thresholds_follow_the_scatter_coordinates() {
        let extent = 3.0;
        let gain = 2.0;
        let references = [(16, gain), (16, gain), (4, 1.0)];
        let result = grids(references, extent, merlin::downstream::qam_display_segments);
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
            grids(references, 0.0, merlin::downstream::qam_display_segments)
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
}
