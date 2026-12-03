/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Passive stage cards from the frozen received-sample and independent verification planes.
use super::{common, qam, spectrum, QamRequest};
use crate::shared::presentation::constants::{MAX_SCATTER_PLOT_POINTS, NORMALIZED_AXIS_CENTER};
use merlin::upstream::{
    BatchReport, IucPerformanceSnapshot, PhyError, QamConstellationRequest,
    ReceiverEstimateRequest, SoftCellRequest, Tap, MAX_QAM_CONSTELLATION_REFERENCES,
};
use serde_json::{json, Value};

/// Bounded pixel columns for the stage card, independent of public observation retention.
const CARD_COLUMNS: usize = 96;

/// Reads the admitted RF coordinates and allocation from the frozen IUC report.
/// # Arguments
/// * `report`, `first`, `count` - Actual run and original physical bin window.
/// # Returns
/// The requested public window, or none when the run has no IUC observation.
/// # Errors
/// Preserves invalid viewport and inconsistent report errors.
pub(super) fn carrier_context(
    report: &BatchReport,
    first: usize,
    count: usize,
) -> Result<Option<IucPerformanceSnapshot>, String> {
    if report.has_iuc_performance() {
        return report
            .iuc_performance(first, count)
            .map(Some)
            .map_err(|error| error.to_string());
    }
    Ok(None)
}

fn primary_loading(report: &BatchReport) -> Option<u8> {
    let us = &report.configuration.us_configuration;
    let slots = us.selected_profile().minislots();
    us.grant()
        .minislots
        .iter()
        .filter_map(|index| slots.get(*index))
        .map(|slot| slot.loading)
        .find(|loading| *loading > 0)
}

/// Opens the unit-reference constellation at the first scheduled data modulation.
/// # Arguments
/// * `report` - Actual run with its frozen selected profile and grant.
/// # Returns
/// A receiver-only request. A profile with no payload opens raw received I/Q.
pub(super) fn equalized_request(report: &BatchReport) -> QamRequest {
    match primary_loading(report) {
        Some(loading) => QamRequest::Constellation(QamConstellationRequest {
            tap: Tap::RxEqualized,
            loading,
            maximum_points: MAX_SCATTER_PLOT_POINTS,
            maximum_references: MAX_QAM_CONSTELLATION_REFERENCES,
        }),
        None => QamRequest::Raw {
            tap: Tap::RxEqualized,
            loading: None,
            maximum_points: MAX_SCATTER_PLOT_POINTS,
        },
    }
}

fn retained<T>(source: Result<T, PhyError>) -> Result<Option<T>, String> {
    match source {
        Ok(value) => Ok(Some(value)),
        Err(PhyError::Unsupported { .. }) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

// The coordinates are for the renderer only. Preserve original index and value
// for inspection; breaking the line or displaying dots is the card's responsibility.
fn series(samples: &[(usize, f64)], caption: &str) -> Value {
    if samples.is_empty() {
        return Value::Null;
    }
    let first = samples.iter().map(|point| point.0).min().unwrap();
    let last = samples.iter().map(|point| point.0).max().unwrap();
    let low = samples
        .iter()
        .map(|point| point.1)
        .fold(f64::INFINITY, f64::min);
    let high = samples
        .iter()
        .map(|point| point.1)
        .fold(f64::NEG_INFINITY, f64::max);
    let points: Vec<_> = samples
        .iter()
        .map(|&(index, value)| {
            let x = if last > first {
                (index - first) as f64 / (last - first) as f64
            } else {
                NORMALIZED_AXIS_CENTER
            };
            let y = if high > low {
                (high - value) / (high - low)
            } else {
                NORMALIZED_AXIS_CENTER
            };
            json!({"x":x, "y":y, "index":index, "value":value})
        })
        .collect();
    json!({"points":points, "caption":caption})
}

// Counts use a fixed zero baseline so equal and zero counts remain visually distinct.
fn counts_chart(values: &[usize], caption: &str) -> Value {
    let maximum = values.iter().copied().max().unwrap_or_default();
    if maximum == 0 {
        return Value::Null;
    }
    let points: Vec<_> = values
        .iter()
        .enumerate()
        .map(|(index, count)| {
            let x = (index as f64 + NORMALIZED_AXIS_CENTER) / values.len() as f64;
            json!({"x":x, "y":1.0 - *count as f64 / maximum as f64, "index":index,"value":count})
        })
        .collect();
    json!({"points":points, "caption":caption})
}

/// Projects current receiver observations into bounded stage thumbnails and scalar counts.
/// # Arguments
/// * `report` - Original complete, cancelled or failed run; this operation never replays it.
/// # Returns
/// Screen coordinates and honest availability for each independently retained receiver plane.
/// # Errors
/// Public observation failures other than unsupported history propagate to the worker.
pub(super) fn project(report: &BatchReport) -> Result<Value, String> {
    let mut display = common::envelope("rx_path", json!({}), json!({}));
    let config = &report.configuration.us_configuration;
    let mode = config.waveform().numerology();
    let verified = report.verification().map_err(|error| error.to_string())?;
    let decisions = carrier_context(report, 0, 1)?;
    let fec = decisions.as_ref().map(|snapshot| &snapshot.fec);
    let soft = report.soft_observations();
    display["iuc"] = config.selected_profile().iuc().into();
    display["run_status"] = json!(report.status);
    display["ber"] = json!(verified.ber);
    display["reference_recovered"] = verified.reference_recovered.into();
    display["counts"] = json!({"missing_symbols":verified.missing_symbols,
        "retained_soft_cells":soft.retained_cells, "compared_bits":verified.compared_source_bits,
        "bit_errors":verified.bit_errors, "total_cw":verified.completed_codewords,
        "clean_cw":fec.map(|f| f.clean_cw), "ccw":fec.map(|f| f.ccw), "ufec":fec.map(|f| f.ufec)});
    let mut plots = json!({});
    if let Some(raw) = retained(report.spectrum(Tap::RxInput, mode))? {
        plots["RxInput"] = spectrum::thumbnail(&raw)?;
        plots["RxInput"]["caption"] = "RX input · linear power/Hz by FFT bin".into();
    }
    if let Some(raw) = retained(report.qam(Tap::RxFft, None, CARD_COLUMNS))? {
        let samples: Vec<_> = raw
            .points
            .iter()
            .map(|point| (point.carrier, point.value.re.hypot(point.value.im)))
            .collect();
        plots["RxFft"] = series(&samples, "Raw |I+jQ| by physical carrier · retained cells");
    }
    if let Some(estimate) = retained(report.receiver_estimate(ReceiverEstimateRequest::default()))?
    {
        // Select one real coefficient in each screen column. Guard and missing bins never
        // become zero-amplitude samples, and the plot is drawn as independent points.
        let column_width = estimate.points.len().div_ceil(CARD_COLUMNS).max(1);
        let samples: Vec<_> = estimate
            .points
            .chunks(column_width)
            .filter_map(|column| {
                column
                    .iter()
                    .find_map(|point| Some((point.physical_carrier, point.amplitude_db?)))
            })
            .collect();
        plots["RxEstimate"] = series(
            &samples,
            "Effective gain (dB) by physical carrier · retained frame",
        );
    }
    if let Some(loading) = primary_loading(report) {
        if let Some(raw) = retained(report.qam(Tap::RxEqualized, Some(loading), CARD_COLUMNS))? {
            plots["RxEqualized"] = qam::thumbnail(report, &raw)?;
            plots["RxEqualized"]["caption"] = "Equalized I/Q · received unit reference".into();
        }
    }
    if soft.retained_cells > 0 {
        let page = report
            .soft_cells(SoftCellRequest {
                first_index: 0,
                maximum_cells: super::fec::MAX_CELL_VIEW_CELLS,
                maximum_llrs: merlin::upstream::MAX_SOFT_CELL_PAGE_LLRS,
            })
            .map_err(|error| error.to_string())?;
        let samples: Vec<_> = page
            .cells
            .iter()
            .flat_map(|cell| {
                cell.demapper_llrs
                    .iter()
                    .enumerate()
                    .map(|(bit, &llr)| (cell.coded_offset + bit, llr))
            })
            .take(CARD_COLUMNS)
            .collect();
        plots["RxSoft"] = series(&samples, "Demapper LLR by coded bit · positive favors zero");
    }
    if let Some(fec) = fec {
        if let Some(last) = fec
            .iterations_histogram
            .iter()
            .rposition(|count| *count > 0)
        {
            plots["RxLdpc"] = counts_chart(
                &fec.iterations_histogram[..=last],
                "Completed codewords by LDPC iterations · whole run",
            );
        }
    }
    if verified.compared_source_bits > 0 {
        let correct = verified
            .compared_source_bits
            .checked_sub(verified.bit_errors)
            .ok_or("Invalid independent source comparison totals.")?;
        plots["RxRecovery"] = counts_chart(
            &[correct, verified.bit_errors],
            "Independently compared bits · correct / erroneous",
        );
    }
    display["plots"] = plots;
    Ok(display)
}
