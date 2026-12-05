/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Exact native model values for the Designer’s loaded and edited traces.
use super::super::plot::{design_frequencies, series_view, Series};
use merlin::upstream::inputs::SyntheticRxmerCapture;
use serde::Deserialize;
use serde_json::Value;
use std::mem::size_of_val;

/// Reads the optional baseline source binding for a design destination.
#[derive(Deserialize)]
struct Destination {
    source: Option<Binding>,
}

/// Identifies the kind of source bound to a design.
#[derive(Deserialize)]
struct Binding {
    kind: String,
}

/// Extracts a design request's physical grid for plotting.
#[derive(Deserialize)]
struct Envelope {
    request: Grid,
}

/// Associates the first carrier, carrier-zero frequency and spacing with its readings.
#[derive(Deserialize)]
struct Grid {
    first_active_subcarrier: u16,
    subcarrier_zero_hz: merlin::common::rf::FrequencyHz,
    subcarrier_spacing_khz: u8,
    values: Samples,
}

/// Holds nullable RxMER readings in decibels in carrier order.
#[derive(Deserialize)]
struct Samples {
    readings_db: Vec<Option<f64>>,
}

/// Pairs the loaded and designed readings on their physical frequency axis.
pub(super) struct ModelPlot {
    first: u16,
    baseline: Box<[Option<f64>]>,
    designed: Box<[Option<f64>]>,
    frequencies: Box<[u64]>,
}

impl ModelPlot {
    /// Obtains the exact native model result and the immutable original overlay.
    /// # Arguments
    /// * `design` - Bounded upstream Designer envelope, including its source binding.
    /// # Returns
    /// Source-bound synthetic model data, or None for formats that use actual wire values.
    /// # Errors
    /// Invalid source binding, public scientific request, physical axis or comparison grid.
    pub(super) fn from_design(design: &str) -> Result<Option<Self>, String> {
        let target: Destination =
            serde_json::from_str(design).map_err(|error| error.to_string())?;
        if target.source.is_none_or(|value| value.kind != "synthetic") {
            return Ok(None);
        }
        let designed = SyntheticRxmerCapture::source_design_readings(design)
            .map_err(|error| error.to_string())?
            .into_boxed_slice();
        let envelope: Envelope = serde_json::from_str(design).map_err(|error| error.to_string())?;
        let grid = envelope.request;
        let baseline = grid.values.readings_db.into_boxed_slice();
        if baseline.len() != designed.len() {
            return Err("Native RxMER design and loaded source extents differ.".into());
        }
        let frequencies = design_frequencies(
            grid.subcarrier_zero_hz,
            grid.first_active_subcarrier,
            grid.subcarrier_spacing_khz,
            baseline.len(),
        )?
        .into_boxed_slice();
        Ok(Some(Self {
            first: grid.first_active_subcarrier,
            baseline,
            designed,
            frequencies,
        }))
    }

    /// Counts the complete backing allocations outside the enclosing retained value.
    /// # Returns
    /// Exact boxed numeric payload bytes for both traces and their shared RF axis.
    /// # Errors
    /// Checked sum overflow before retention.
    pub(super) fn bytes(&self) -> Result<usize, String> {
        size_of_val(self.baseline.as_ref())
            .checked_add(size_of_val(self.designed.as_ref()))
            .and_then(|bytes| bytes.checked_add(size_of_val(self.frequencies.as_ref())))
            .ok_or_else(|| "Native RxMER model preview size overflowed.".into())
    }

    /// Projects original record coordinates using the same bounded chart as wire inputs.
    /// # Arguments
    /// * `first`, `count` - Original-record viewport. Zero count restores the full span.
    /// # Returns
    /// Paired dB traces, physical indices and frequency centers without wire conversion.
    /// # Errors
    /// An invalid viewport or unrepresentable plot.
    pub(super) fn viewport(&self, first: usize, count: usize) -> Result<Value, String> {
        series_view(
            Series {
                readings: &self.designed,
                comparison: Some(&self.baseline),
                physical_first: usize::from(self.first),
                frequencies_hz: Some(&self.frequencies),
                plane: "native synthetic RxMER model",
            },
            first,
            count,
        )
    }
}
