/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Optional PyO3 conversions only; the high-level Rust API owns all science.
mod admission;
mod channel;
mod channel_design;
mod constants;
mod controller;
mod designer;
mod execution;
mod full_loop;
mod inputs;
mod measurement;
mod options;
mod physical;
mod profile_capture;
mod project;
mod quantities;
mod receiver;
mod references;
mod reports;
mod retention;
mod rxmer_export;
mod sequence;
mod spectrum;
mod transmitter;
mod workbench;
use merlin::downstream as api;

fn spectrum_settings(
    rbw_hz: Option<merlin::common::rf::ResolutionBandwidthHz>,
    window: Option<&str>,
    beta: Option<f64>,
) -> pyo3::PyResult<Option<api::SpectrumSettings>> {
    if rbw_hz.is_none() && window.is_none() && beta.is_none() {
        return Ok(None);
    }
    let name = window.unwrap_or("Hann");
    let taper =
        serde_json::from_value::<api::SpectrumWindow>(serde_json::Value::String(name.into()))
            .ok()
            .or_else(|| {
                api::SpectrumWindow::ALL
                    .into_iter()
                    .find(|item| item.name().eq_ignore_ascii_case(name))
            })
            .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("Unknown spectrum window."))?;
    Ok(Some(
        api::SpectrumSettings {
            rbw_hz: rbw_hz.unwrap_or(merlin::upstream::DEFAULT_RBW_HZ),
            window: taper,
            window_parameters: beta.map(|beta| api::WindowParameters { beta }),
        }
        .validated()
        .map_err(|_| {
            pyo3::exceptions::PyValueError::new_err(
                "Unsupported RBW or window parameters; only Kaiser accepts beta in [0,32].",
            )
        })?,
    ))
}

mod upstream;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
pyo3::create_exception!(
    merlin,
    ApiError,
    PyException,
    "Structured native API failure. Read code (ErrorCode) and message (str); do not parse text for categories. Run outcomes and partial science remain in report status."
);
/// Maps a downstream public failure into the existing structured native exception.
///
/// # Arguments
/// * `error` - Owned public failure with its category, message and optional original cause.
///
/// # Returns
/// Exception preserving category/message and copying the optional original engine code.
/// Source codes come from the typed Rust getter, without parsing display text.
pub(crate) fn error(error: api::ApiError) -> PyErr {
    Python::attach(|py| {
        let exception = ApiError::new_err(error.message().to_owned());
        let _ = exception
            .value(py)
            .setattr("code", PyErrorCode::from(error.code()));
        let _ = exception.value(py).setattr("message", error.message());
        let _ = exception
            .value(py)
            .setattr("engine_code", error.engine_code());
        exception
    })
}
/// Read object from json from the native Rust snapshot.
/// # Returns
/// The immutable native value named by this read-only property.
/// # Errors
/// Preserves structured Rust validation errors and Python conversion failures.
pub(crate) fn object_from_json(py: Python<'_>, json: &str) -> PyResult<Py<PyAny>> {
    Ok(py.import("json")?.call_method1("loads", (json,))?.unbind())
}
/// Registers native conversion types; importing this module runs no simulation.
/// # Arguments
/// * `module` - Python-owned extension namespace.
/// # Returns
/// Registered types and a version string.
/// # Errors
/// Propagates Python allocation/registration failures.
#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    module.add_function(wrap_pyfunction!(references::downstream_edges, module)?)?;
    module.add_function(wrap_pyfunction!(references::downstream_segments, module)?)?;
    module.add_class::<PyErrorCode>()?;
    module.add_class::<spectrum::PySpectrumCalibration>()?;
    let window_keys: Vec<String> = api::SpectrumWindow::ALL
        .iter()
        .map(|window| {
            let serde_json::Value::String(key) = serde_json::json!(window) else {
                unreachable!("spectrum window variants are string tags")
            };
            key
        })
        .collect();
    module.add("_spectrum_window_keys", window_keys)?;

    module.add("ApiError", module.py().get_type::<ApiError>())?;
    for name in ["field", "offset", "legacy_code", "engine_code"] {
        module
            .py()
            .get_type::<ApiError>()
            .setattr(name, module.py().None())?;
    }
    module.add_function(wrap_pyfunction!(
        execution::validate_execution_policy,
        module
    )?)?;
    module.add_function(wrap_pyfunction!(references::minimum_snr_db, module)?)?;
    module.add_function(wrap_pyfunction!(execution::payload_policy, module)?)?;
    quantities::register(module)?;
    admission::register(module)?;
    channel::register(module)?;
    profile_capture::register(module)?;
    designer::register(module)?;
    sequence::register(module)?;
    transmitter::register(module)?;
    full_loop::register(module)?;
    inputs::register(module)?;
    receiver::register(module)?;
    options::register(module)?;
    reports::register(module)?;
    controller::register(module)?;
    workbench::register(module)?;
    project::register(module)?;
    module.add_class::<retention::PyRetainedFootprint>()?;
    upstream::register(module)?;
    Ok(())
}

/// Structured Rust error categories; never derived by parsing a message.
#[pyclass(
    from_py_object,
    eq,
    eq_int,
    frozen,
    module = "merlin",
    name = "ErrorCode"
)]
#[derive(Clone, Copy, PartialEq)]
enum PyErrorCode {
    InvalidInput,
    UnsupportedFormat,
    UnsupportedDecoderContract,
    UnsupportedCapability,
    MissingSetting,
    IncompatibleGrid,
    IncompatibleRoles,
    InvalidIdentifier,
    AssociationFailed,
    AmbiguousTimestamp,
    MissingCoverage,
    ResourceLimit,
    Io,
    Busy,
    Engine,
}
impl From<api::ErrorCode> for PyErrorCode {
    /// Read from from the native Rust snapshot.
    /// # Arguments
    /// * `value` - Value in the declared domain units, or an already validated Rust-backed quantity.
    /// # Returns
    /// The immutable native value named by this read-only property.
    fn from(value: api::ErrorCode) -> Self {
        match value {
            api::ErrorCode::InvalidInput => Self::InvalidInput,
            api::ErrorCode::UnsupportedFormat => Self::UnsupportedFormat,
            api::ErrorCode::UnsupportedDecoderContract => Self::UnsupportedDecoderContract,
            api::ErrorCode::UnsupportedCapability => Self::UnsupportedCapability,
            api::ErrorCode::MissingSetting => Self::MissingSetting,
            api::ErrorCode::IncompatibleGrid => Self::IncompatibleGrid,
            api::ErrorCode::IncompatibleRoles => Self::IncompatibleRoles,
            api::ErrorCode::InvalidIdentifier => Self::InvalidIdentifier,
            api::ErrorCode::AssociationFailed => Self::AssociationFailed,
            api::ErrorCode::AmbiguousTimestamp => Self::AmbiguousTimestamp,
            api::ErrorCode::MissingCoverage => Self::MissingCoverage,
            api::ErrorCode::ResourceLimit => Self::ResourceLimit,
            api::ErrorCode::Io => Self::Io,
            api::ErrorCode::Busy => Self::Busy,
            api::ErrorCode::Engine => Self::Engine,
        }
    }
}
