/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Display-sized CM transmitter observations from the existing public report.
use super::{common, qam};
use merlin::upstream::{BatchReport, PhyError, SpectrumSnapshot, Tap};
use serde_json::{json, Value};

// Cards are roughly this many logical pixels wide. Keep full data in the instrument.
const SPECTRUM_PREVIEW_COLUMNS: usize = 96;
// Bound raw constellation markers independently of spectral resolution.
const QAM_PREVIEW_POINTS: usize = 128;

/// Summarizes a retained run for the CM transmitter window on the instrument worker.
/// # Arguments
/// * `report` - Actual completed or partial upstream report.
/// # Returns
/// Exact whole-run counters and display-bounded views at four distinct TX planes.
/// # Errors
/// Propagates malformed observations. Missing history stays local to its own card.
pub(super) fn project(report: &BatchReport) -> Result<Value, String> {
    let mut display = common::envelope("tx_path", json!({}), json!({}));
    display["generated_bits"] = report.generated_source_bits.to_string().into();
    display["planned_words"] = report.planned.codewords.to_string().into();
    for tap in [Tap::TxGrid, Tap::TxPreEq] {
        display["plots"][format!("{tap:?}")] = match report.qam(tap, None, QAM_PREVIEW_POINTS) {
            Ok(source) => qam::thumbnail(&source)?,
            Err(PhyError::Unsupported { .. }) => Value::Null,
            Err(error) => return Err(error.to_string()),
        };
    }
    let mode = report
        .configuration
        .us_configuration
        .waveform()
        .numerology();
    for tap in [Tap::TxUseful, Tap::TxOutput] {
        display["plots"][format!("{tap:?}")] = match report.spectrum(tap, mode) {
            Ok(source) => spectrum_thumbnail(&source)?,
            Err(PhyError::Unsupported { .. }) => Value::Null,
            Err(error) => return Err(error.to_string()),
        };
    }
    Ok(display)
}

// Use the strongest original bin in each display column so narrow peaks remain visible.
// The full linear PSD and absolute bin coordinates belong to the Spectrum instrument.
fn spectrum_thumbnail(source: &SpectrumSnapshot) -> Result<Value, String> {
    let powers = &source.power_per_hz;
    if powers.len() != source.fft_len
        || powers.is_empty()
        || powers
            .iter()
            .any(|power| !power.is_finite() || *power < 0.0)
    {
        return Err("Invalid retained spectrum for the CM transmitter.".into());
    }
    let peak = powers.iter().copied().fold(0.0_f64, f64::max);
    let bins_per_column = powers.len().div_ceil(SPECTRUM_PREVIEW_COLUMNS);
    let points: Vec<_> = powers
        .chunks(bins_per_column)
        .enumerate()
        .map(|(column, bins)| {
            let (offset, power) = bins
                .iter()
                .enumerate()
                .max_by(|left, right| left.1.total_cmp(right.1))
                .expect("Spectrum chunks are nonempty");
            let bin = column * bins_per_column + offset;
            let x = bin as f64 / (powers.len() - 1).max(1) as f64;
            let y = if peak > 0.0 { 1.0 - power / peak } else { 1.0 };
            json!({"x": x, "y": y})
        })
        .collect();
    Ok(json!({"points":points}))
}
