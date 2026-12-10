/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Presentation queries over shared immutable response, likelihood and decoder results.
use super::selection::{archive, Query};
use crate::downstream::common::constants::{
    DIAGNOSTIC_AXIS_PADDING_FRACTION, DIAGNOSTIC_CURVE_BUCKETS, DIAGNOSTIC_CURVE_TICK_INTERVALS,
    DIAGNOSTIC_MIN_AXIS_PADDING, INITIAL_RESPONSE_VELOCITY_PERCENT, MAX_RESPONSE_SELECTOR_BYTES,
    MAX_RESPONSE_VELOCITY_PERCENT, MIN_RESPONSE_VELOCITY_PERCENT, RECEIVER_LLR_BIN_CENTRE_FRACTION,
    RESPONSE_COMPARISON_SOURCE, RESPONSE_CONFIGURED_SOURCE, RESPONSE_DELAY_VIEW,
    RESPONSE_ESTIMATED_SOURCE, RESPONSE_GAIN_VIEW, RESPONSE_IMPULSE_VIEW,
    RESPONSE_MAX_SNAPSHOT_INDEX, RESPONSE_PHASE_VIEW, RESPONSE_REAL_VIEW, RESPONSE_RESIDUAL_SOURCE,
};
use crate::downstream::simulation::closed_loop::latest;
use crate::downstream::workbench::session::Context;
use crate::shared::presentation::constants::{HERTZ_PER_MEGAHERTZ, PERCENT_PER_UNIT};
use merlin::downstream::{ApiError, ApiResult, FullLoopDecoderSoftView, FullLoopSoftValueView};
use merlin::downstream::{ErrorCode, FullLoopResponseQuery, FullLoopResponseSource, FullLoopStage};
use serde::Deserialize;
use serde_json::{json, Value};

fn empty(reason: &str) -> Value {
    json!({"available":false,"reason":reason,"error":reason,"points":[],"x_ticks":[],"y_ticks":[]})
}
/// Projects an ordered response into at most1024 min/max groups with gaps.
/// # Arguments
/// * `x` - Same-length increasing physical coordinates.
/// * `values` - Optional numerical readings; None preserves an excluded gap.
/// * `axis`, `coordinate` - Display labels and units for readings and coordinates.
/// # Returns
/// Small chart JSON with normalized points and independent physical tick labels.
pub(crate) fn curve(x: &[f64], values: &[Option<f64>], axis: &str, coordinate: &str) -> Value {
    let minimum = values
        .iter()
        .flatten()
        .copied()
        .reduce(f64::min)
        .unwrap_or(0.0);
    let maximum = values
        .iter()
        .flatten()
        .copied()
        .reduce(f64::max)
        .unwrap_or(1.0);
    let pad =
        ((maximum - minimum) * DIAGNOSTIC_AXIS_PADDING_FRACTION).max(DIAGNOSTIC_MIN_AXIS_PADDING);
    let lower = if axis.contains("count") {
        (minimum - pad).max(0.0)
    } else {
        minimum - pad
    };
    let upper = if axis.contains("relative to peak") {
        0.0
    } else {
        maximum + pad
    };
    let first = x.first().copied().unwrap_or(0.0);
    let span = (x.last().copied().unwrap_or(1.0) - first).max(f64::EPSILON);
    let mut points = Vec::new();
    let chunk = values.len().div_ceil(DIAGNOSTIC_CURVE_BUCKETS).max(1);
    let mut gap = true;
    for (i, group) in values.chunks(chunk).enumerate() {
        if group.iter().any(Option::is_none) {
            gap = true;
            continue;
        }
        let low = group
            .iter()
            .flatten()
            .copied()
            .reduce(f64::min)
            .unwrap_or(0.0);
        let high = group
            .iter()
            .flatten()
            .copied()
            .reduce(f64::max)
            .unwrap_or(0.0);
        let index = (i * chunk + group.len() / 2).min(x.len().saturating_sub(1));
        points.push(json!({"x":(x[index]-first)/span,"y":(upper-high)/(upper-lower),"minimum_y":(upper-low)/(upper-lower),"gap":gap,"readout":format!("{:.4} {coordinate} · {:.4}…{:.4} {axis}",x[index],low,high)}));
        gap = false;
    }
    let x_ticks: Vec<_> = (0..=DIAGNOSTIC_CURVE_TICK_INTERVALS)
        .map(|i| json!({"x":f64::from(i)/f64::from(DIAGNOSTIC_CURVE_TICK_INTERVALS),"label":format!("{:.3}",first+span*f64::from(i)/f64::from(DIAGNOSTIC_CURVE_TICK_INTERVALS))}))
        .collect();
    let y_ticks: Vec<_> = (0..=DIAGNOSTIC_CURVE_TICK_INTERVALS)
        .map(
            |i| json!({"y":f64::from(i)/f64::from(DIAGNOSTIC_CURVE_TICK_INTERVALS),"label":format!("{:.2}",upper-(upper-lower)*f64::from(i)/f64::from(DIAGNOSTIC_CURVE_TICK_INTERVALS))}),
        )
        .collect();
    json!({"available":!points.is_empty(),"points":points,"x_ticks":x_ticks,"y_ticks":y_ticks,"axis_label":axis,"frequency_label":coordinate})
}
/// Selects a response snapshot, display metric and propagation velocity setting.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ResponseQuery {
    source: usize,
    snapshot: usize,
    view: usize,
    velocity_percent: u32,
}
impl Default for ResponseQuery {
    /// Selects the existing configured-gain view and explicit uniform-cable ruler.
    /// # Returns
    /// Passive UI selectors; no response, estimate or receiver is generated.
    fn default() -> Self {
        Self {
            source: RESPONSE_CONFIGURED_SOURCE,
            snapshot: 0,
            view: RESPONSE_GAIN_VIEW,
            velocity_percent: INITIAL_RESPONSE_VELOCITY_PERCENT,
        }
    }
}
/// Formats response H or actual estimated H-hat, keeping their reference planes distinct.
/// # Arguments
/// * `context` - Exact downstream owner; never inferred from tab selection.
/// * `document` - Small response/source/snapshot/view/VF selection JSON.
/// # Returns
/// At most1024 min/max groups plus original snapshot metadata; no run is started.
/// # Errors
/// Rejects invalid selection or unavailable estimates, never substitutes supplied coefficients.
pub(crate) fn response(context: &Context, document: &str) -> Result<Value, String> {
    if document.len() > MAX_RESPONSE_SELECTOR_BYTES {
        return Err("Response selector exceeds bounds.".into());
    }
    let query: ResponseQuery = serde_json::from_str(document).map_err(|e| e.to_string())?;
    if query.source > RESPONSE_RESIDUAL_SOURCE
        || query.view > RESPONSE_DELAY_VIEW
        || query.snapshot > RESPONSE_MAX_SNAPSHOT_INDEX
        || !(MIN_RESPONSE_VELOCITY_PERCENT..=MAX_RESPONSE_VELOCITY_PERCENT)
            .contains(&query.velocity_percent)
    {
        return Err("Invalid response selector.".into());
    }
    if query.source == RESPONSE_COMPARISON_SOURCE {
        let mut document: Value =
            serde_json::from_str(document).map_err(|error| error.to_string())?;
        document["source"] = json!(RESPONSE_CONFIGURED_SOURCE);
        let mut applied = response(context, &document.to_string())?;
        document["source"] = json!(RESPONSE_ESTIMATED_SOURCE);
        applied["comparison"] = response(context, &document.to_string())?;
        return Ok(applied);
    }
    let result = latest(context).ok_or("Run the closed loop to retain response observations.")?;
    let settings = &result.job.settings;
    let backend = result.backend();
    let layout = backend
        .inputs()
        .transmission
        .physical_layout(&backend.inputs().profile, 0, 0, 0)
        .map_err(|error| error.to_string())?
        .layout;
    let snapshots = backend
        .stage_inventory()
        .iter()
        .find(|info| info.stage == FullLoopStage::RxChannelEstimate)
        .map_or(0, |info| info.snapshots);
    let snapshots = (0..snapshots)
        .map(|index| {
            backend
                .stage(FullLoopStage::RxChannelEstimate, index, Default::default())
                .map(|event| event.context.channel_symbol_index.unwrap_or(0))
                .map_err(|error| error.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let source = if query.source == RESPONSE_CONFIGURED_SOURCE {
        FullLoopResponseSource::Configured
    } else if query.source == RESPONSE_RESIDUAL_SOURCE {
        FullLoopResponseSource::Residual {
            snapshot: query.snapshot,
        }
    } else {
        FullLoopResponseSource::ReceiverEstimate {
            snapshot: query.snapshot,
        }
    };
    let observed = match backend.response(FullLoopResponseQuery {
        source,
        velocity_factor: f64::from(query.velocity_percent) / PERCENT_PER_UNIT,
    }) {
        Ok(observed) => observed,
        Err(error)
            if query.source != RESPONSE_CONFIGURED_SOURCE
                && matches!(
                    error.code(),
                    ErrorCode::MissingCoverage | ErrorCode::InvalidIdentifier
                ) =>
        {
            let mut state=empty("No receiver H-hat snapshot. Enable MCE or pilot-estimated correction and run again; supplied H is not an estimate.");
            state["snapshots"] = json!(snapshots);
            return Ok(state);
        }
        Err(error) => return Err(error.to_string()),
    };
    let response = observed.diagnostics;
    let (values, x, axis, coordinate) = if query.view != RESPONSE_IMPULSE_VIEW {
        let values = match query.view {
            RESPONSE_GAIN_VIEW => response.gain_db.clone(),
            RESPONSE_PHASE_VIEW => response.phase_degrees.clone(),
            RESPONSE_REAL_VIEW => response.real.clone(),
            RESPONSE_DELAY_VIEW => observed.group_delay_us,
            _ => response.imaginary.clone(),
        };
        let x: Vec<_> = layout
            .carriers
            .iter()
            .map(|carrier| f64::from(carrier.frequency_hz) / HERTZ_PER_MEGAHERTZ)
            .collect();
        (
            values,
            x,
            [
                "Gain · dB",
                "Wrapped phase · degrees",
                "Real H · linear",
                "Imaginary H · linear",
                "",
                "Group delay · µs",
            ][query.view],
            "Frequency (MHz)",
        )
    } else {
        (
            response
                .impulse_db_relative_peak
                .iter()
                .copied()
                .map(Some)
                .collect(),
            response.delay_microseconds.clone(),
            "Band-limited impulse power · dB relative to peak",
            "Signed delay (µs)",
        )
    };
    let mut state = curve(&x, &values, axis, coordinate);
    if query.view != RESPONSE_IMPULSE_VIEW {
        state["start"] = json!(0);
        state["count"] = json!(layout.fft_bins);
        crate::spectrum_view::plc::annotate(
            &mut state,
            &layout,
            0,
            layout.fft_bins,
            layout.spacing_hz,
        );
    }
    state["snapshots"] = json!(snapshots);
    state["compensation"] = json!(observed.compensation);
    state["fit"] = json!(observed.filter_fit);
    state["summary"] = json!(format!(
        "{} · {} observed bins · correction {}",
        if query.source == RESPONSE_CONFIGURED_SOURCE {
            "Applied reference H (channel input)"
        } else if query.source == RESPONSE_RESIDUAL_SOURCE {
            "Diagonal residual H / Ĥ"
        } else {
            "Receiver pilot-estimated H-hat"
        },
        response.available_bins,
        super::selection::correction_name(settings.receiver_mode)
    ));
    if query.view == RESPONSE_IMPULSE_VIEW {
        state["detail"]=json!(format!("Peak delay: {:.4} µs · extra path {:.2} ft · two-way spacing {:.2} ft · VF {:.2}. Band-limited estimate; not guaranteed echo protection.",response.peak_delay_microseconds,response.peak_extra_path_feet,response.peak_two_way_spacing_feet,f64::from(query.velocity_percent)/PERCENT_PER_UNIT));
    }
    if let Some(reliability) = &result.job.receiver_reliability {
        state["mce"] = json!({"tracking":reliability.tracking,"raw_noise_power":reliability.raw_noise_power,"noise_text":format!("{:.3e}",reliability.raw_noise_power),"compared_pilots":reliability.compared_pilots});
    }
    state["filter"] = json!(result.job.channel_filter);
    Ok(state)
}
/// Returns exact received-cell slicing and actual post-descrambling soft values.
/// # Arguments
/// * `context` - Exact downstream owner; never inferred from tab selection.
/// * `document` - Same bounded selection used by the QAM analyzer.
/// * `decoder_input` - Select the separately retained coding-order payload LDPC input.
/// # Returns
/// At most128 physical decisions and a bounded likelihood histogram; no FEC inputs change.
/// # Errors
/// Rejects invalid queries or unsupported/nonnumeric retained observations.
pub(crate) fn slicer(
    context: &Context,
    document: &str,
    decoder_input: bool,
) -> Result<Value, String> {
    let query = Query::parse(document)?;
    let result = latest(context).ok_or("Run the closed loop to inspect decisions and LLRs.")?;
    let archived = match archive(context, &query, &result) {
        Ok(value) => value,
        Err(reason) => {
            return Ok(
                json!({"available":false,"rows":[],"reason":reason,"diagnostic":crate::downstream::help::static_diagnostic("QamRunUnavailable")}),
            )
        }
    };
    if decoder_input {
        let observed = match decoder_view(&result, archived.as_deref()) {
            Ok(observed) => observed,
            Err(cause) if cause.code() == ErrorCode::MissingCoverage => {
                return Ok(
                    json!({"available":false,"rows":[],"confidence":{},"llr":{},"reason":"No payload LDPC-input LLRs retained for this run."}),
                )
            }
            Err(cause) => return Err(cause.to_string()),
        };
        let count = observed.view.statistics.count;
        let confidence = super::soft_display::confidence(&observed.view)?;
        let histogram = soft_histogram(&observed.view);
        return Ok(
            json!({"available":count>0,"rows":[],"confidence":confidence,"llr":observed.view.statistics,"histogram":histogram,"reason":"No payload LDPC-input LLRs retained for this run.","detail":format!("Actual rx.bits.inverse · first retained word {:?} · {count} coding-order LLRs. Cell/window selectors apply to the cell view, not this separately retained codeword.",observed.context.codeword_index)}),
        );
    }
    let request = query.backend(0)?;
    let decisions = match archived.as_deref() {
        Some(snapshot) => snapshot.backend.cell_decisions(request.clone()),
        None => result.backend().cell_decisions(request.clone()),
    }
    .map_err(|cause| cause.to_string())?;
    let soft = match archived.as_deref() {
        Some(snapshot) => snapshot.backend.cell_soft_view(request),
        None => result.backend().cell_soft_view(request),
    }
    .map_err(|cause| cause.to_string())?;
    let rows:Vec<_>=decisions.rows.iter().map(|row| {
        let cell=&row.cell;let decision=&row.decision;
        json!({"bin":cell.physical_bin,"symbol":cell.channel_symbol_index,"source_symbol":cell.source_symbol_index,"order":cell.modulation_order,"iq":cell.after_equalization,"normalized_iq":decision.normalized_iq,"neighborhood":super::soft_display::neighborhood(usize::from(cell.modulation_order),usize::from(decision.normalized.label)),"label":decision.normalized.label,"reference":decision.reference_iq,"distance_squared":decision.distance_squared,"llrs":cell.llrs})
    }).collect();
    let confidence = super::soft_display::confidence(&soft.view)?;
    let histogram = soft_histogram(&soft.view);
    Ok(
        json!({"available":!rows.is_empty(),"rows":rows,"confidence":confidence,"llr":soft.view.statistics,"histogram":histogram,"reason":"No retained received cells match the selection.","detail":format!("{} selected cells · first128 physical nearest-symbol decisions. Cell LLRs are actual post-descrambling receiver values (first2048 cells); labels are pre-descrambling physical decisions and do not feed FEC. {}",decisions.selection.selected_cells,if soft.view.statistics.count==0 {"This protected stream has no retained soft boundary; no LLRs are synthesized."} else {"Positive LLR favors zero; negative favors one."})}),
    )
}
fn decoder_view(
    result: &crate::downstream::simulation::closed_loop::ResultData,
    snapshot: Option<&super::qam_history::Snapshot>,
) -> ApiResult<FullLoopDecoderSoftView> {
    if let Some(snapshot) = snapshot {
        return snapshot.backend.decoder_soft_view();
    }
    if let Some(info) = result
        .backend()
        .stage_inventory()
        .into_iter()
        .find(|info| info.stage == FullLoopStage::PayloadLdpcInput)
    {
        for index in 0..info.snapshots {
            let view = result.backend().decoder_soft_view(index)?;
            if view.view.statistics.count > 0 {
                return Ok(view);
            }
        }
    }
    Err(ApiError::new(
        ErrorCode::MissingCoverage,
        "No nonempty payload decoder observation retained",
    ))
}
fn soft_histogram(view: &FullLoopSoftValueView) -> Value {
    let statistics = &view.statistics;
    // Preserve the legacy drawing label midpoint; counts/interval extent come from Rust.
    let x: Vec<_> = (0..statistics.histogram.len())
        .map(|index| {
            -statistics.histogram_limit
                + (statistics.histogram_limit + statistics.histogram_limit)
                    * (index as f64 + RECEIVER_LLR_BIN_CENTRE_FRACTION)
                    / statistics.histogram.len() as f64
        })
        .collect();
    let y: Vec<_> = statistics
        .histogram
        .iter()
        .map(|count| Some(*count as f64))
        .collect();
    curve(&x, &y, "Retained LLR count", "LLR · log P(0)/P(1)")
}
/// Returns genuine bounded decoder counters and completed word outcomes from the shared job.
/// # Arguments
/// * `context` - Exact downstream owner; never inferred from tab selection.
/// # Returns
/// Actual scalar totals, fixed iteration histogram and at most64 retained word records.
pub(crate) fn fec(context: &Context) -> Value {
    let Some(result) = latest(context) else {
        return empty("Run the closed loop, then open FEC Monitor.");
    };
    super::fec::snapshot(&result)
}
