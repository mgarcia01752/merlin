// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Presentation of the public native CM correction observation.
use super::super::captures::plot::{scalar_series_view, Series};
use merlin::upstream::{
    inputs::{
        analyze_pre_eq, CorrectionOperation, CorrectionPlane, MeasuredExperiment, PreEqMetric,
    },
    Simulation,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Selects a symbol, correction plane, metric and carrier range from Pre-Eq input.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(in crate::upstream::workbench) struct Request {
    symbol: usize,
    plane: CorrectionPlane,
    metric: PreEqMetric,
    first: usize,
    count: usize,
    details: bool,
}

/// Projects native measurements to the same bounded plot used for channel inputs.
/// # Arguments
/// * `simulation`, `request` - Admitted session and read-only display selection.
/// # Returns
/// Bank choices and one visible metric on the requested physical carrier range.
/// # Errors
/// An invalid bank, viewport or unavailable configuration.
pub(super) fn project(
    simulation: &Simulation,
    measured_source: Option<&[u8]>,
    request: Request,
) -> Result<Value, String> {
    let response = analyze_pre_eq(simulation, request.symbol, request.plane, request.metric)
        .map_err(|err| err.to_string())?;
    let (axis, unit) = match request.metric {
        PreEqMetric::Magnitude => ("Magnitude (dB)", "dB"),
        PreEqMetric::GroupDelay => ("Group delay (ns)", "ns"),
        PreEqMetric::Phase => ("Phase (degrees)", "°"),
        PreEqMetric::Real => ("Real coefficient", ""),
        PreEqMetric::Imaginary => ("Imaginary coefficient", ""),
    };
    let plane = match request.plane {
        CorrectionPlane::Applied => "Applied CM transmit correction C",
        CorrectionPlane::Input => "Source coefficients before correction playback",
    };
    let viewport = scalar_series_view(
        Series {
            readings: &response.readings,
            comparison: None,
            physical_first: 0,
            frequencies_hz: response.frequencies_hz.as_deref(),
            plane,
        },
        request.first,
        request.count,
        axis,
        unit,
        "value",
    )?;
    let origin = if request.details {
        measured_source
            .map(|bytes| {
                MeasuredExperiment::from_json(bytes).and_then(|plan| {
                    plan.pre_eq_origin(response.activations[response.selected].bank_id)
                })
            })
            .transpose()
            .map_err(|error| error.to_string())?
            .flatten()
    } else {
        None
    };
    let banks: Vec<_> = response
        .activations
        .iter()
        .map(|bank| {
            let role = match bank.operation {
                CorrectionOperation::Unity => "Unity",
                CorrectionOperation::Initial => "Initial",
                CorrectionOperation::Snapshot => "Snapshot",
                CorrectionOperation::Set => "SET",
                CorrectionOperation::Adjust => "ADJUST",
            };
            json!({"symbol":bank.symbol, "label":format!("Symbol {} · {role}",bank.symbol),
            "bank":bank.bank_id.to_string(),"base":bank.base_bank.map(|v|v.to_string()),
            "probe":bank.probe.map(|v|v.to_string())})
        })
        .collect();
    Ok(
        json!({"kind":"pre_eq_input","selection":request,"banks":banks,
        "selected":response.selected,"origin":origin,"viewport":viewport,"plane":plane}),
    )
}
