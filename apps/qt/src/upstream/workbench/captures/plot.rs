/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Read-only plotting of original and accepted RxMER on native physical grids.
use super::constants::{
    CAPTURE_PLOT_CARRIER_TICK_INTERVALS, CAPTURE_PLOT_DB_TICK_INTERVALS,
    CAPTURE_PLOT_FLAT_PADDING_DB, MAX_CAPTURE_PLOT_POINTS,
};
use crate::shared::presentation::constants::{HERTZ_PER_MEGAHERTZ, NORMALIZED_AXIS_CENTER};
use merlin::upstream::inputs::RxmerCapture;
use serde_json::{json, Value};

/// Projects a finite original capture rectangle for the shared measurement plot.
/// # Arguments
/// * `capture` - Actual public decoded source retaining original dB/null readings.
/// * `first`, `count` - Original record offset and span; zero chooses the remaining
///   bounded plot prefix, independently from the source inspector table page.
/// # Returns
/// Original physical coordinates and unchanged readings with pure screen scales.
/// Missing readings remain null and break curves; no frequency origin or profile,
/// association, calibrated power or simulated measurement is inferred.
/// # Errors
/// Invalid source/viewport bounds, nonfinite values or exhausted point policy.
pub(super) fn viewport(
    capture: &RxmerCapture,
    first: usize,
    count: usize,
) -> Result<Value, String> {
    with_comparison(capture, None, first, count)
}

/// Fits original and designed observations to one display axis without editing values.
/// # Arguments
/// * `capture`, `comparison` - Same physical grid, exact original optional dB readings.
/// * `first`, `count` - Existing bounded original-record viewport.
/// # Returns
/// Shared plotting scales and independently retained gap positions for both curves.
/// # Errors
/// Mismatched comparison grids or the existing original-viewport failures.
pub(super) fn with_comparison(
    capture: &RxmerCapture,
    comparison: Option<&RxmerCapture>,
    first: usize,
    count: usize,
) -> Result<Value, String> {
    if comparison.is_some_and(|other| {
        other.header().subcarrier_zero_hz != capture.header().subcarrier_zero_hz
            || other.header().first_active_subcarrier != capture.header().first_active_subcarrier
            || other.header().subcarrier_spacing_khz != capture.header().subcarrier_spacing_khz
            || other.readings_db().len() != capture.readings_db().len()
    }) {
        return Err("RxMER comparison grids do not match.".into());
    }
    // A synthetic Designer baseline declares the exact RF grid in the accepted
    // wire request. Raw-file inspection remains explicitly unassociated.
    let frequencies_hz = comparison
        .map(|_| {
            let header = capture.header();
            design_frequencies(
                header.subcarrier_zero_hz,
                header.first_active_subcarrier,
                header.subcarrier_spacing_khz,
                capture.readings_db().len(),
            )
        })
        .transpose()?;
    let plane = if comparison.is_some() {
        "synthetic CMTS RxMER design"
    } else {
        "unassociated inspection only"
    };
    series_view(
        Series {
            readings: capture.readings_db(),
            comparison: comparison.map(RxmerCapture::readings_db),
            physical_first: usize::from(capture.header().first_active_subcarrier),
            frequencies_hz: frequencies_hz.as_deref(),
            plane,
        },
        first,
        count,
    )
}

/// Projects the public physical grid onto the shared Designer RF axis.
/// # Arguments
/// * `zero_hz`, `first`, `spacing_khz`, `count` - Exact native baseline origin, extent and units.
/// # Returns
/// RF center for each original record, including positions with missing readings.
/// # Errors
/// Any frequency outside the public grid's supported index/frequency range.
pub(super) fn design_frequencies(
    zero_hz: u32,
    first: u16,
    spacing_khz: u8,
    count: usize,
) -> Result<Vec<u64>, String> {
    let grid = merlin::downstream::FrequencyGrid {
        zero_frequency_hz: zero_hz,
        first_subcarrier_index: first,
        spacing_hz: u32::from(spacing_khz)
            * crate::shared::presentation::constants::HERTZ_PER_KILOHERTZ as u32,
        sample_count: count,
    };
    (0..grid.sample_count)
        .map(|index| grid.frequency(index).map(u64::from))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())
}

/// One bounded physical carrier span. RF centers exist only with an authoritative origin.
pub(in crate::upstream::workbench) struct Series<'a> {
    pub(in crate::upstream::workbench) readings: &'a [Option<f64>],
    pub(in crate::upstream::workbench) comparison: Option<&'a [Option<f64>]>,
    pub(in crate::upstream::workbench) physical_first: usize,
    pub(in crate::upstream::workbench) frequencies_hz: Option<&'a [u64]>,
    pub(in crate::upstream::workbench) plane: &'static str,
}

/// Projects decoded input or configured playback to the shared RxMER chart.
/// # Arguments
/// * `series` - Exact dB/null observations plus physical-bin and optional RF coordinates.
/// * `first`, `count` - Record offset and span; zero count fits the remaining source.
/// # Returns
/// Bounded screen points, independent gap markers, exact bin identities and axis labels.
/// # Errors
/// Inconsistent grids, invalid extents or display-budget violations.
pub(in crate::upstream::workbench) fn series_view(
    series: Series<'_>,
    first: usize,
    count: usize,
) -> Result<Value, String> {
    scalar_series_view(
        series,
        first,
        count,
        "Original upstream RxMER (dB)",
        "dB",
        "rxmer_db",
    )
}

/// Projects a bounded physical grid with metric-specific axis and hover units.
/// # Arguments
/// * `series`, `first`, `count` - Original grid, viewport start and extent.
/// * `axis_label`, `unit`, `value_key` - Scalar display contract.
/// # Returns
/// Screen coordinates and exact scalar readings, preserving gaps.
/// # Errors
/// Invalid extent, incompatible grids or nonfinite observations.
pub(in crate::upstream::workbench) fn scalar_series_view(
    series: Series<'_>,
    first: usize,
    count: usize,
    axis_label: &str,
    unit: &str,
    value_key: &str,
) -> Result<Value, String> {
    let Series {
        readings,
        comparison,
        physical_first,
        frequencies_hz,
        plane,
    } = series;
    let total = readings.len();
    if frequencies_hz.is_some_and(|frequencies| frequencies.len() != total)
        || comparison.is_some_and(|other| other.len() != total)
    {
        return Err("Measurement plot grids do not match.".into());
    }
    let axis = if frequencies_hz.is_some() {
        "Frequency (MHz)"
    } else {
        "Original physical subcarrier index"
    };
    if total == 0 {
        if first != 0 || count != 0 {
            return Err(
                "An empty measurement source accepts only the zero-origin empty plot.".into(),
            );
        }
        return Ok(json!({"points":[],"x_ticks":[],"y_ticks":[],"bands":[],
            "start":0,"count":0,"total":0,"maximum_count":MAX_CAPTURE_PLOT_POINTS,
            "axis_label":axis_label,
            "frequency_label":"Original physical subcarrier index",
            "summary":"No original RxMER records; unassociated inspection only."}));
    }
    if first >= total {
        return Err("Measurement plot origin is outside the original source.".into());
    }
    let remaining = total - first;
    let count = if count == 0 {
        remaining.min(MAX_CAPTURE_PLOT_POINTS)
    } else {
        count
    };
    if count > MAX_CAPTURE_PLOT_POINTS || count > remaining {
        return Err(
            "Measurement plot extent exceeds its original source or display policy.".into(),
        );
    }
    // Stable full-source fitting needs only two scalars, not another reading Vec.
    let mut fit: Option<(f64, f64)> = None;
    for value in readings
        .iter()
        .chain(comparison.into_iter().flatten())
        .flatten()
        .copied()
    {
        if !value.is_finite() {
            return Err("Nonfinite original measurement.".into());
        }
        fit = Some(match fit {
            Some((bottom, top)) => (bottom.min(value), top.max(value)),
            None => (value, value),
        });
    }
    let (mut bottom, mut top) = fit.unwrap_or((0.0, CAPTURE_PLOT_FLAT_PADDING_DB));
    if top == bottom {
        top += CAPTURE_PLOT_FLAT_PADDING_DB;
        bottom -= CAPTURE_PLOT_FLAT_PADDING_DB;
    }
    let x = |index: usize| {
        if count == 1 {
            NORMALIZED_AXIS_CENTER
        } else {
            (index - first) as f64 / (count - 1) as f64
        }
    };
    let points_for = |readings: &[Option<f64>]| -> Vec<Value> {
        (first..first + count)
            .map(|index| {
                let value = readings[index];
                let y = value.map(|value| (top - value) / (top - bottom));
                let carrier = physical_first + index;
                let coordinate = match frequencies_hz {
                    Some(frequencies) => {
                        let mhz = frequencies[index] as f64 / HERTZ_PER_MEGAHERTZ;
                        format!("{mhz:.3} MHz · Physical carrier {carrier}")
                    }
                    None => format!("Physical carrier {carrier}"),
                };
                let label = match value {
                    Some(value) => format!("{value:.2} {unit}").trim_end().to_owned(),
                    None => "Unavailable original reading".into(),
                };
                json!({
                    "x":x(index), "y":y, "minimum_y":y, "gap":value.is_none(),
                    "record":index, "physical_carrier":carrier, (value_key):value,
                    "readout":format!("{coordinate} · {label}")
                })
            })
            .collect()
    };
    let points = points_for(readings);
    let comparison = comparison.map(points_for).unwrap_or_default();
    let intervals = (count - 1).min(CAPTURE_PLOT_CARRIER_TICK_INTERVALS);
    let x_ticks: Vec<_> = (0..=intervals)
        .map(|tick| {
            let index = first + ((count - 1) * tick).checked_div(intervals).unwrap_or(0);
            let label = match frequencies_hz {
                Some(frequencies) => {
                    format!("{:.3}", frequencies[index] as f64 / HERTZ_PER_MEGAHERTZ)
                }
                None => (physical_first + index).to_string(),
            };
            json!({"x":x(index),"label":label})
        })
        .collect();
    let y_ticks: Vec<_> = (0..=CAPTURE_PLOT_DB_TICK_INTERVALS)
        .map(|tick| {
            let y = f64::from(tick) / f64::from(CAPTURE_PLOT_DB_TICK_INTERVALS);
            json!({"x":y,"label":format!("{:.2}",top-y*(top-bottom))})
        })
        .collect();
    Ok(
        json!({"points":points,"comparison":comparison,"db_range":[bottom,top],"x_ticks":x_ticks,"y_ticks":y_ticks,"bands":[],
        "first_bin":physical_first + first,"first_hz":frequencies_hz.map(|hz| hz[first]),
        "spacing_hz":frequencies_hz.and_then(|hz| hz.get(1).map(|second| second - hz[0])),
        "start":first,"count":count,"total":total,"maximum_count":MAX_CAPTURE_PLOT_POINTS,"axis_label":axis_label,
        "frequency_label":axis,
        "summary":format!("Records {}–{} of {total}; {plane}{}",first+1,first+count,
            if fit.is_none() {"; no finite readings"} else {""})}),
    )
}
