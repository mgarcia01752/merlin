/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Display-sized CM transmitter observations from the existing public report.
use super::{common, qam};
use merlin::upstream::{BatchReport, PhyError, Tap};
use serde_json::{json, Value};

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
            Ok(source) => qam::thumbnail(report, &source)?,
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
            Ok(source) => super::spectrum::thumbnail(&source)?,
            Err(PhyError::Unsupported { .. }) => Value::Null,
            Err(error) => return Err(error.to_string()),
        };
    }
    Ok(display)
}
