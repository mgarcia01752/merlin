/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Screen-only scatter coordinates over original or backend-normalized QAM.
use super::{common, QamRequest};
use crate::shared::presentation::constants::{SCATTER_AXIS_CENTER, SCATTER_HEADROOM_RATIO};
use crate::shared::presentation::qam_grid::PlotPosition;
use merlin::common::qam::{BitsPerSymbol, IqAmplitude};
use merlin::upstream::{
    BatchReport, CellRole, Iq, MerValue, PhyError, QamMerReading, QamPoint, Tap,
    MAX_QAM_CONSTELLATION_REFERENCES, MAX_QAM_PAIR_POINTS, MAX_QAM_QUERY_POINTS,
};
use serde_json::{json, Value};

// Symmetric display extent for an all-zero plot, never a scientific amplitude floor.
const ZERO_SCATTER_DISPLAY_EXTENT: IqAmplitude = 1.0;

/// Associates one observed I/Q point with its series and retained inspection metadata.
struct Marker {
    value: Iq,
    role: Value,
    series: &'static str,
    readout: String,
    detail: Value,
}

/// Queries one existing QAM operation and projects only screen coordinates.
/// # Arguments
/// * `report`, `request` - Immutable actual owner and complete typed selection.
/// # Returns
/// An unadmitted finite candidate with original details and operation copy limits.
/// # Errors
/// Public request failures, invalid values or screen extent overflow.
pub(super) fn project(report: &BatchReport, request: QamRequest) -> Result<Value, String> {
    let tap = match request {
        QamRequest::Raw { tap, .. } => tap,
        QamRequest::Constellation(request) => request.tap,
        QamRequest::Pairing(request) => request.left,
    };
    let mut display = common::envelope("qam", choices(report, tap)?, selection(request));
    display["limits"] = json!({"maximum_points":MAX_QAM_QUERY_POINTS,
        "maximum_references":MAX_QAM_CONSTELLATION_REFERENCES,"maximum_pairs":MAX_QAM_PAIR_POINTS});
    let mut metadata = common::report_metadata(report);
    metadata["iuc"] = report
        .configuration
        .us_configuration
        .selected_profile()
        .iuc()
        .into();
    let mut points = Vec::new();
    let mut references = Vec::new();
    match request {
        QamRequest::Raw {
            tap,
            loading,
            maximum_points,
        } => {
            let source = match report.qam(tap, loading, maximum_points) {
                Ok(source) => source,
                Err(error) => return common::unavailable(display, error),
            };
            let reading = report
                .qam_mer(tap, loading)
                .map_err(|error| error.to_string())?;
            display["mer_text"] = mer_label(&reading).into();
            metadata["matched_tx_reference"] = json!(reading);
            metadata["tap"] = json!(source.tap);
            metadata["reference_plane"] =
                "Original actual stage I/Q; no unit-reference normalization.".into();
            metadata["copied_points"] = source.points.len().into();
            metadata["copy_limit"] = maximum_points.into();
            let fft_context = if source.tap == Tap::RxFft {
                metadata["reference_plane"] = "Raw received FFT bins at retained resource visits. Guard, excluded and unscheduled bins have no retained cell I/Q.".into();
                super::receiver::carrier_context(report, 0, 0)?
            } else {
                None
            };
            let mode = report
                .configuration
                .us_configuration
                .waveform()
                .numerology();
            for point in &source.points {
                let mut display = marker(point, point.value, "actual")?;
                if source.tap == Tap::RxFft {
                    let carrier = fft_context
                        .as_ref()
                        .and_then(|s| s.carriers.get(point.carrier));
                    let rf = carrier.and_then(|c| c.frequency_hz);
                    display.detail["frequency_hz"] = json!(rf);
                    display.detail["allocation"] = json!(carrier.map(|c| c.allocation));
                    display.detail["spacing_hz"] = mode.spacing_hz().into();
                    if let Some(hz) = rf {
                        display.readout.push_str(&format!(" · {hz} Hz"));
                    }
                    display.readout.push_str(&format!(" · {:?}", point.role));
                }
                points.push(display);
            }
        }
        QamRequest::Constellation(request) => {
            let source = match report.qam_constellation(request) {
                Ok(source) => source,
                Err(error) => return common::unavailable(display, error),
            };
            let reading = report
                .qam_mer(source.tap, Some(source.payload_loading))
                .map_err(|error| error.to_string())?;
            display["mer_text"] = mer_label(&reading).into();
            metadata["matched_tx_reference"] = json!(reading);
            metadata["tap"] = json!(source.tap);
            metadata["reference_plane"] = match source.tap {
                Tap::RxEqualized => "Actual received I/Q after equalization and role-gain removal. Markers overlay the canonical reference for the selected loading.",
                _ => "Actual retained I/Q in the backend unit-reference plane.",
            }.into();
            metadata["normalization"] = json!(source.normalization);
            metadata["units"] = source.units.into();
            metadata["bit_order"] = source.bit_order.into();
            metadata["payload_loading"] = source.payload_loading.into();
            metadata["reference_bits"] = source.reference_bits.into();
            metadata["retained_matching_points"] = source.retained_matching_points.into();
            metadata["capped"] = source.capped.into();
            for point in &source.points {
                let mut value = marker(&point.observation, point.unit_value, "unit_reference")?;
                value.detail["normalization_divisor"] = json!(point.normalization_divisor);
                value.detail["unit_value"] = json!(point.unit_value);
                points.push(value);
            }
            for point in &source.references {
                references.push(Marker {
                    value: point.value,
                    role: "reference".into(),
                    series: "reference",
                    readout: format!(
                        "Canonical MSB-first label {} · I {} · Q {}",
                        point.label, point.value.re, point.value.im
                    ),
                    detail: json!({"label":point.label,"value":point.value}),
                });
            }
        }
        QamRequest::Pairing(request) => {
            let source = match report.qam_pairing(request) {
                Ok(source) => source,
                Err(error) => return common::unavailable(display, error),
            };
            display["mer_text"] = format!(
                "{:?}: {}\n{:?}: {}",
                source.left,
                mer_label(&source.left_mer),
                source.right,
                mer_label(&source.right_mer)
            )
            .into();
            metadata["left_tx_reference"] = json!(source.left_mer);
            metadata["right_tx_reference"] = json!(source.right_mer);
            metadata["left"] = json!(source.left);
            metadata["right"] = json!(source.right);
            metadata["reference_plane"] =
                "Exact actual-stage pairs; each side retains its original amplitude plane.".into();
            metadata["left_selected"] = source.left_selected.into();
            metadata["right_selected"] = source.right_selected.into();
            metadata["matched_total"] = source.matched_total.into();
            metadata["unpaired_left"] = source.unpaired_left.into();
            metadata["unpaired_right"] = source.unpaired_right.into();
            metadata["capped"] = source.capped.into();
            for pair in &source.pairs {
                points.push(marker(&pair.left, pair.left.value, "left")?);
                points.push(marker(&pair.right, pair.right.value, "right")?);
            }
            if source.pairs.is_empty() {
                display["status"] = "unavailable".into();
                display["message"] =
                    "No exact retained physical-coordinate pairs are available.".into();
            }
        }
    }
    display["metadata"] = metadata;
    let mut scatter = scatter(points, references)?;
    let levels = match request {
        QamRequest::Raw { tap, loading, .. } => report.qam_reference_levels(tap, loading),
        QamRequest::Constellation(request) => vec![(1_u16 << request.loading.max(1), 1.0)],
        QamRequest::Pairing(request) => {
            let mut levels = report.qam_reference_levels(request.left, request.loading);
            levels.extend(report.qam_reference_levels(request.right, request.loading));
            levels
        }
    };
    scatter["decision_grids"] = crate::shared::presentation::qam_grid::grids(
        levels,
        scatter["extent"].as_f64().unwrap(),
        merlin::upstream::qam_display_segments,
    );
    display["scatter"] = scatter;
    Ok(display)
}

/// Projects a bounded retained physical grid into the same screen plane as the full QAM view.
/// # Arguments
/// * `source` - The actual public tap and its retained points, in original order.
/// # Returns
/// Only the two drawing coordinates per point for the small stage card.
/// # Errors
/// Nonfinite samples and screen extent overflow propagate to the worker.
pub(super) fn thumbnail(
    report: &BatchReport,
    source: &merlin::upstream::QamSnapshot,
) -> Result<Value, String> {
    let values = source.points.iter().map(|point| point.value);
    let extent = scatter_extent(values.clone())?;
    let points: Vec<_> = values
        .map(|value| {
            let (x, y) = scatter_position(value, extent);
            json!({"x":x, "y":y})
        })
        .collect();
    let grids = crate::shared::presentation::qam_grid::grids(
        report.qam_reference_levels(source.tap, None),
        extent,
        merlin::upstream::qam_display_segments,
    );
    Ok(json!({"extent":extent, "points":points, "decision_grids":grids}))
}

fn mer_label(reading: &QamMerReading) -> String {
    let db = match reading.mer {
        MerValue::FiniteDb(value) => Some(value),
        _ => None,
    };
    crate::shared::presentation::qam_grid::metric_label(
        db,
        reading.mer == MerValue::ZeroError,
        reading.rms_evm_percent,
    )
}

fn choices(report: &BatchReport, selected: Tap) -> Result<Value, String> {
    let taps: Vec<_> = report
        .options
        .retained_taps
        .iter()
        .copied()
        .filter(|tap| common::cell_tap(*tap))
        .map(|tap| {
            Ok(json!({"value":tap,"label":format!("{tap:?}"),
            "available":available(report,tap,None)?,
            "unit_reference":matches!(tap,Tap::TxGrid|Tap::RxEqualized)}))
        })
        .collect::<Result<Vec<_>, String>>()?;
    // Discover the complete public selector domain through the existing filter.
    // Base profile loading alone omits complementary-cell loadings; deriving
    // those numerically here would duplicate science. A capped unfiltered query
    // also cannot prove that later retained points contain no other loading.
    // Exactly 256 filters scan the existing bounded history (currently at most
    // 65536 retained points); each copies at most one point, off the GUI thread.
    let mut loadings = Vec::new();
    for loading in u8::MIN..=u8::MAX {
        if available(report, selected, Some(loading))? {
            loadings.push(loading);
        }
    }
    Ok(
        json!({"taps":taps,"modes":[{"label":"Actual raw I/Q","value":"raw"},
        {"label":"Backend unit reference","value":"constellation"},
        {"label":"Exact actual-stage pairs","value":"pairing"}],
        "loadings":std::iter::once(json!({"value":null,"label":"All retained loadings"})).chain(loadings.into_iter().map(|loading|json!({
        "value":loading,"label":if loading==0 {"Known pilots (zero payload bits)".into()}else{format!("{loading} payload bits per cell")}
    }))).collect::<Vec<_>>()}),
    )
}

fn available(
    report: &BatchReport,
    tap: Tap,
    loading: Option<BitsPerSymbol>,
) -> Result<bool, String> {
    match report.qam(tap, loading, 1) {
        Ok(_) => Ok(true),
        Err(PhyError::Unsupported { .. }) => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}

/// Echoes exactly the complete flat request without deriving scientific settings.
/// # Arguments
/// * `request` - Actual typed mode, tap/loading selections and copy limits.
/// # Returns
/// Serde-compatible scalar transport for this same operation.
pub(super) fn selection(request: QamRequest) -> Value {
    match request {
        QamRequest::Raw {
            tap,
            loading,
            maximum_points,
        } => json!({"mode":"raw","tap":tap,"loading":loading,"maximum_points":maximum_points}),
        QamRequest::Constellation(request) => json!({"mode":"constellation","tap":request.tap,
            "loading":request.loading,"maximum_points":request.maximum_points,"maximum_references":request.maximum_references}),
        QamRequest::Pairing(request) => {
            json!({"mode":"pairing","left":request.left,"right":request.right,
            "loading":request.loading,"maximum_pairs":request.maximum_pairs})
        }
    }
}

fn marker(point: &QamPoint, value: Iq, series: &'static str) -> Result<Marker, String> {
    Ok(Marker {
        value,
        role: match point.role {
            CellRole::Data => "data",
            CellRole::Complementary => "complementary",
            CellRole::KnownPilot => "known_pilot",
        }
        .into(),
        series,
        readout: format!(
            "{series} · frame {} · symbol {} · carrier {} · loading {} · raw I {} · raw Q {}",
            point.frame, point.symbol, point.carrier, point.loading, point.value.re, point.value.im
        ),
        detail: common::point_detail(point)?,
    })
}

fn scatter_extent(values: impl Iterator<Item = Iq>) -> Result<IqAmplitude, String> {
    let mut extent = 0.0_f64;
    for value in values {
        if !value.re.is_finite() || !value.im.is_finite() {
            return Err("Nonfinite upstream scatter value.".into());
        }
        extent = extent.max(value.re.abs()).max(value.im.abs());
    }
    if extent == 0.0 {
        extent = ZERO_SCATTER_DISPLAY_EXTENT;
    }
    extent *= SCATTER_HEADROOM_RATIO;
    if !extent.is_finite() {
        return Err("Upstream scatter screen extent overflowed.".into());
    }
    Ok(extent)
}

fn scatter_position(value: Iq, extent: IqAmplitude) -> PlotPosition {
    (
        SCATTER_AXIS_CENTER + (value.re / extent) * SCATTER_AXIS_CENTER,
        SCATTER_AXIS_CENTER - (value.im / extent) * SCATTER_AXIS_CENTER,
    )
}

fn scatter(points: Vec<Marker>, references: Vec<Marker>) -> Result<Value, String> {
    let extent = scatter_extent(points.iter().chain(&references).map(|point| point.value))?;
    let project = |point: Marker| {
        let (x, y) = scatter_position(point.value, extent);
        json!({"x":x, "y":y,
        "role":point.role,"series":point.series,"readout":point.readout,"detail":point.detail})
    };
    Ok(
        json!({"extent":extent,"points":points.into_iter().map(project).collect::<Vec<_>>(),
        "references":references.into_iter().map(project).collect::<Vec<_>>()}),
    )
}
