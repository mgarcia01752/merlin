/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Strict Python conversions for shared public execution intent.
use merlin::common::{ExecutionPolicy, PayloadAmount, PayloadUnit};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PyInt},
};

/// Reads a bounded policy mapping without coercing booleans, floats or strings.
/// # Arguments
/// * `mapping` - Exact Python mode and optional positive integer bit count.
/// # Returns
/// The direction-neutral Rust policy, or a Python input error before planning.
pub(crate) fn policy(mapping: &Bound<'_, PyDict>) -> PyResult<ExecutionPolicy> {
    let mode = mapping
        .get_item("mode")?
        .ok_or_else(|| PyValueError::new_err("Missing execution mode."))?;
    match mode.extract::<&str>()? {
        "allocation" if mapping.len() == 1 => Ok(ExecutionPolicy::Allocation),
        "payload" if mapping.len() == 2 => {
            let bits = mapping
                .get_item("requested_bits")?
                .ok_or_else(|| PyValueError::new_err("Payload mode requires requested_bits."))?;
            let requested_bits = positive_integer(&bits)?;
            Ok(ExecutionPolicy::Payload { requested_bits })
        }
        _ => Err(PyValueError::new_err(
            "Unknown execution mode or unexpected policy fields.",
        )),
    }
}

fn positive_integer(value: &Bound<'_, PyAny>) -> PyResult<u64> {
    if !value.is_exact_instance_of::<PyInt>() {
        return Err(PyValueError::new_err(
            "A positive integer payload count is required.",
        ));
    }
    let value = value.extract::<u64>()?;
    if value == 0 {
        return Err(PyValueError::new_err(
            "A payload must contain at least one bit.",
        ));
    }
    Ok(value)
}

/// Validates and returns a canonical execution policy mapping for either direction.
#[pyfunction]
pub(crate) fn validate_execution_policy(
    py: Python<'_>,
    mapping: &Bound<'_, PyDict>,
) -> PyResult<Py<PyAny>> {
    let value = policy(mapping)?;
    crate::object_from_json(
        py,
        &serde_json::to_string(&value).expect("Execution policy is serializable"),
    )
}

/// Builds exact payload-driven execution intent from a positive integer and a display unit.
#[pyfunction]
pub(crate) fn payload_policy(
    py: Python<'_>,
    value: &Bound<'_, PyAny>,
    unit: &str,
) -> PyResult<Py<PyAny>> {
    let unit = match unit {
        "bits" => PayloadUnit::Bits,
        "bytes" => PayloadUnit::Bytes,
        "KiB" => PayloadUnit::KiB,
        "MiB" => PayloadUnit::MiB,
        _ => return Err(PyValueError::new_err("Use bits, bytes, KiB, or MiB.")),
    };
    let bits = PayloadAmount {
        value: positive_integer(value)?,
        unit,
    }
    .checked_bits()
    .ok_or_else(|| PyValueError::new_err("Payload exceeds the exact bit-count limit."))?;
    let result = PyDict::new(py);
    result.set_item("mode", "payload")?;
    result.set_item("requested_bits", bits)?;
    Ok(result.into_any().unbind())
}
