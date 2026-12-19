/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! One per-carrier arithmetic implementation for compatible DS and CMTS observations.
use crate::pnm::data_type::{CaptureTime, FrequencyHz, RxMerDb, SubcarrierIdx};
use serde::Serialize;
use std::fmt;

/// Analysis failure independent of binary-decoder offsets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxMerAnalysisError(pub &'static str);
/// Source order used for reproducible statistics and export provenance.
#[derive(Debug, Clone, Serialize)]
pub struct Source {
    pub name: String,
    pub capture_time: CaptureTime,
}

/// Statistics across valid readings at exactly one carrier center.
#[derive(Debug, Clone, Serialize)]
pub struct AggregatePoint {
    pub sample_index: usize,
    pub frequency_hz: FrequencyHz,
    pub minimum_db: Option<RxMerDb>,
    pub average_db: Option<RxMerDb>,
    pub maximum_db: Option<RxMerDb>,
    pub valid_count: usize,
}
pub(crate) struct AggregationGrid {
    pub zero_frequency_hz: FrequencyHz,
    pub first_index: SubcarrierIdx,
    pub spacing_hz: FrequencyHz,
    pub sample_count: usize,
}
pub(crate) enum Readings<'capture> {
    DecodedDb(&'capture [Option<f64>]),
    QuarterDb(&'capture [u8]),
}
impl fmt::Display for RxMerAnalysisError {
    /// Describes invalid analysis input without leaking capture contents.
    /// # Arguments
    /// * `formatter` - Destination for the static diagnostic.
    /// # Returns
    /// Formatting result.
    /// # Errors
    /// Propagates formatter write failures.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}
impl std::error::Error for RxMerAnalysisError {}
impl Readings<'_> {
    fn len(&self) -> usize {
        match self {
            Self::DecodedDb(values) => values.len(),
            Self::QuarterDb(values) => values.len(),
        }
    }
    fn at(&self, index: usize) -> Option<f64> {
        match self {
            Self::DecodedDb(values) => values[index],
            Self::QuarterDb(values) => crate::pnm::parser::decode_rxmer_value(values[index]),
        }
    }
}

// O(carriers*capture_count) time; O(carriers) output, without copying raw source arrays.
pub(crate) fn calculate(
    grid: AggregationGrid,
    observations: &[Readings<'_>],
) -> Result<Vec<AggregatePoint>, RxMerAnalysisError> {
    if observations.is_empty()
        || grid.sample_count == 0
        || grid.spacing_hz == 0
        || observations
            .iter()
            .any(|readings| readings.len() != grid.sample_count)
    {
        return Err(RxMerAnalysisError(
            "RxMER aggregation requires nonempty matching positive-spacing grids.",
        ));
    }
    let first_hz = u32::from(grid.first_index)
        .checked_mul(grid.spacing_hz)
        .and_then(|offset| grid.zero_frequency_hz.checked_add(offset))
        .ok_or(RxMerAnalysisError("RxMER grid overflows."))?;
    let mut points = Vec::with_capacity(grid.sample_count);
    for index in 0..grid.sample_count {
        let frequency_hz = u32::try_from(index)
            .ok()
            .and_then(|index| index.checked_mul(grid.spacing_hz))
            .and_then(|offset| first_hz.checked_add(offset))
            .ok_or(RxMerAnalysisError("RxMER grid overflows."))?;
        let mut minimum: Option<f64> = None;
        let mut maximum: Option<f64> = None;
        let mut sum = 0.0;
        let mut count = 0;
        for readings in observations {
            if let Some(value) = readings.at(index) {
                if !value.is_finite() {
                    return Err(RxMerAnalysisError(
                        "RxMER readings must be finite or unavailable.",
                    ));
                }
                minimum = Some(minimum.map_or(value, |old| old.min(value)));
                maximum = Some(maximum.map_or(value, |old| old.max(value)));
                sum += value;
                count += 1;
            }
        }
        if !sum.is_finite() {
            return Err(RxMerAnalysisError("RxMER mean overflows."));
        }
        points.push(AggregatePoint {
            sample_index: index,
            frequency_hz,
            minimum_db: minimum,
            average_db: (count > 0).then(|| sum / count as f64),
            maximum_db: maximum,
            valid_count: count,
        });
    }
    Ok(points)
}
