/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Bounded Qt views over the public downstream channel transfer designer.
use crate::downstream::{instruments::receiver::diagnostics::curve, workbench::session::Inputs};
use crate::shared::presentation::constants::HERTZ_PER_MEGAHERTZ;
use merlin::downstream::{
    ChannelDesignBaseline, ChannelDesignRequest, EchoPreset, ReflectionCoefficient,
    ReflectionTunnel, COAX_REFERENCE_OHMS,
};
use serde::Deserialize;
use serde_json::{json, Value};

/// Starting captured-fit policy. Engineers can edit these values before acceptance.
const INITIAL_MEMORY_SAMPLES: usize = 2048;
const INITIAL_SHIFT_SAMPLES: usize = INITIAL_MEMORY_SAMPLES / 2;
const INITIAL_RMS_VOLTAGE_ERROR: f64 = 0.25;
const INITIAL_PEAK_VOLTAGE_ERROR: f64 = 1.0;

/// A selection of original sample offsets, where count zero selects the full span.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Span {
    start: usize,
    count: usize,
}

/// Scientific ordinate requested for the frequency pane.
#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Ordinate {
    #[default]
    Magnitude,
    Wrapped,
    Unwrapped,
    GroupDelay,
}

/// Native designer view request; initialization and preview never change accepted options.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Query {
    Initialize {
        captured: bool,
    },
    Preview {
        recipe: Box<ChannelDesignRequest>,
        ordinate: Ordinate,
        frequency: Span,
        impulse: Span,
    },
}

fn viewport(x: &[f64], y: &[Option<f64>], span: Span, unit: &str, axis: &str) -> Value {
    let total = x.len();
    let count = if span.count == 0 {
        total
    } else {
        span.count.clamp(1, total)
    };
    let start = span.start.min(total - count);
    let range = start..start + count;
    let mut view = curve(&x[range.clone()], &y[range], unit, axis);
    view["start"] = json!(start);
    view["count"] = json!(count);
    view["total"] = json!(total);
    view
}

/// Projects only the requested bounded curves. The accepted input snapshot supplies capture identity.
pub(crate) fn view(inputs: &Inputs, document: &str) -> Result<Value, String> {
    let query: Query = serde_json::from_str(document).map_err(|e| e.to_string())?;
    match query {
        Query::Initialize { captured } => {
            let profile = inputs
                .profile
                .as_ref()
                .ok_or("Apply a downstream modulation profile to establish the frequency grid.")?;
            let recipe = if captured {
                let capture = inputs.response.as_ref().ok_or(
                    "Apply a channel estimation capture before choosing a measured baseline.",
                )?;
                ChannelDesignRequest::from_capture(
                    capture,
                    INITIAL_MEMORY_SAMPLES,
                    INITIAL_SHIFT_SAMPLES,
                    INITIAL_RMS_VOLTAGE_ERROR,
                    INITIAL_PEAK_VOLTAGE_ERROR,
                )
                .map_err(|e| e.to_string())?
            } else {
                ChannelDesignRequest::unity(profile.key.grid.clone())
            };
            // Editable example values for a short mismatched coaxial section.
            let initial_tunnel = ReflectionTunnel {
                line_ohms: COAX_REFERENCE_OHMS,
                near: ReflectionCoefficient::Resistance { ohms: 50.0 },
                far: ReflectionCoefficient::Resistance { ohms: 112.5 },
                separation_metres: 60.0,
                velocity_factor: 0.8,
                one_way_loss_db: 0.0,
                maximum_round_trips: 2,
                minimum_level_dbc: -60.0,
            };
            Ok(json!({"recipe":recipe,"presets":EchoPreset::registry(),
                "has_capture":inputs.response.is_some(),"tunnel":initial_tunnel}))
        }
        Query::Preview {
            recipe,
            ordinate,
            frequency,
            impulse,
        } => {
            let original = match recipe.baseline {
                ChannelDesignBaseline::Unity => None,
                ChannelDesignBaseline::Capture { .. } => inputs.response.as_ref(),
            };
            let preview = recipe.preview(original).map_err(|e| e.to_string())?;
            let x = (0..recipe.grid.sample_count)
                .map(|i| {
                    recipe
                        .grid
                        .frequency(i)
                        .map(|hz| f64::from(hz) / HERTZ_PER_MEGAHERTZ)
                        .map_err(|e| e.to_string())
                })
                .collect::<Result<Vec<_>, _>>()?;
            let (y, label) = match ordinate {
                Ordinate::Magnitude => (&preview.magnitude_db, "Realized magnitude (dB)"),
                Ordinate::Wrapped => (&preview.wrapped_degrees, "Wrapped phase (°)"),
                Ordinate::Unwrapped => (&preview.unwrapped_degrees, "Unwrapped phase (°)"),
                Ordinate::GroupDelay => (&preview.group_delay_us, "Group delay (µs)"),
            };
            let time = (0..preview.coefficients.len())
                .map(|i| i as f64)
                .collect::<Vec<_>>();
            let voltage = preview
                .coefficients
                .iter()
                .map(|iq| Some(iq[0].hypot(iq[1])))
                .collect::<Vec<_>>();
            Ok(
                json!({"frequency":viewport(&x,y,frequency,label,"Frequency (MHz)"),
                "impulse":viewport(&time,&voltage,impulse,"Causal impulse magnitude (relative voltage)","Delay (waveform samples)"),
                "diagnostics":preview.diagnostics,"modified":preview.modified_from_preset,
                "omitted_voltage":preview.path_plan.omitted_relative_voltage_bound}),
            )
        }
    }
}
