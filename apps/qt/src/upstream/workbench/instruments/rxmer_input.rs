/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Display the idle upstream project's accepted RxMER, independent of raw-file inspection.
use super::super::captures::plot::{series_view, Series};
use merlin::upstream::Simulation;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(in crate::upstream::workbench) struct Request {
    source_index: Option<usize>,
    symbol: usize,
    first: usize,
    count: usize,
}

/// Projects the selected accepted reference on its exact physical carrier grid.
/// # Arguments
/// * `simulation` - Current idle upstream session, before or after execution.
/// * `request` - Optional source selection, grant symbol and bounded viewport.
/// * `measured` - Whether actual measured-plan association was admitted at Open.
/// # Returns
/// Effective or individual-source dB values; absent RxMER is explicitly unavailable.
/// # Errors
/// Invalid source, base-grant symbol or chart extent, including foreign selections.
pub(super) fn project(
    simulation: &Simulation,
    request: Request,
    measured: bool,
) -> Result<Value, String> {
    let Some(snapshot) = simulation
        .configured_rxmer(request.source_index, request.symbol)
        .map_err(|error| error.to_string())?
    else {
        let reason = "This upstream configuration has no accepted RxMER input.";
        return Ok(
            json!({"kind":"rxmer_input","status":"unavailable","available":false,"reason":reason,
            "selection":request,"sources":[],"contributors":[],"policy":"","symbol_count":0,"measured":measured,
            "metadata":{"reference_plane":reason},"viewport":{"points":[],"error":reason}}),
        );
    };
    let plane = match (measured, request.source_index) {
        (true, None) => "Effective RxMER from associated CMTS inputs",
        (true, Some(_)) => "Associated CMTS RxMER source",
        (false, None) => "Effective synthetic upstream RxMER",
        (false, Some(_)) => "Accepted synthetic upstream RxMER source",
    };
    // Auto-fit on first open. Explicit pan, zoom and Full Span always address
    // the complete physical FFT, including unobserved leading or trailing bins.
    let (first, count) = if request.first == 0 && request.count == 0 {
        let first = snapshot
            .readings_db
            .iter()
            .position(Option::is_some)
            .unwrap_or(0);
        let end = snapshot
            .readings_db
            .iter()
            .rposition(Option::is_some)
            .map_or(snapshot.readings_db.len(), |last| last + 1);
        (first, end - first)
    } else {
        (request.first, request.count)
    };
    let mut viewport = series_view(
        Series {
            readings: &snapshot.readings_db,
            comparison: None,
            physical_first: 0,
            frequencies_hz: snapshot.frequencies_hz.as_deref(),
            plane,
        },
        first,
        count,
    )?;
    viewport["axis_label"] = "RxMER (dB)".into();
    let sources: Vec<_> = snapshot
        .source_ids
        .iter()
        .enumerate()
        .map(|(index, id)| {
            let label = format!("Source {} · ID {id}", index + 1);
            json!({"id": id.to_string(), "label": label})
        })
        .collect();
    let contributors = snapshot
        .contributors
        .iter()
        .map(|(id, weight)| (id.to_string(), weight))
        .collect::<Vec<_>>();
    Ok(
        json!({"kind":"rxmer_input","status":"ready","available":true,"reason":"",
        "measured":measured,"sources":sources,"policy":snapshot.policy,"symbol_count":snapshot.symbol_count,
        "selection":request, "metadata":{"reference_plane":plane,
        "configuration_generation":snapshot.configuration_generation.to_string()},
        "contributors":contributors,"viewport":viewport}),
    )
}
