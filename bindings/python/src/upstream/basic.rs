/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Owned Basic OFDMA recipes and read-only profile inspections from the upstream facade.
use super::{api, document::PyDocument, error};
use pyo3::{prelude::*, types::PyBytes};

pyo3::create_exception!(
    upstream,
    BasicOfdmaError,
    crate::ApiError,
    "Structured upstream Basic input diagnostic with a stable field, source pointer and optional interval or IUC."
);

fn basic_error(cause: api::BasicOfdmaError) -> PyErr {
    Python::attach(|py| -> PyResult<PyErr> {
        let message = cause.to_string();
        let exception = BasicOfdmaError::new_err(message.clone());
        let instance = exception.value(py);
        instance.setattr("message", message)?;
        instance.setattr("code", crate::PyErrorCode::from(cause.category))?;
        instance.setattr("category", format!("{:?}", cause.category))?;
        instance.setattr("engine_code", py.None())?;
        instance.setattr("legacy_code", py.None())?;
        instance.setattr("offset", py.None())?;
        instance.setattr("field", cause.field)?;
        instance.setattr("pointer", cause.pointer)?;
        instance.setattr("interval", cause.interval.map(Vec::from))?;
        instance.setattr("iuc", cause.iuc)?;
        instance.setattr("cause", cause.cause)?;
        Ok(exception)
    })
    .unwrap_or_else(|error| error)
}

/// Exposes the admitted Basic OFDMA recipe and its generated configuration.
#[pyclass(frozen, module = "merlin.upstream", name = "BasicOfdmaConfiguration")]
pub(crate) struct PyBasic(pub(crate) api::BasicOfdmaConfiguration);

#[pymethods]
impl PyBasic {
    /// Admits an immutable ordinary DOCSIS 3.1 recipe through the public Rust builder.
    /// # Arguments
    /// * `bytes` - Exact Basic v1 JSON, including original whitespace.
    /// # Returns
    /// Owned recipe with a prepared canonical document. No session is mutated or run.
    /// # Errors
    /// Raises BasicOfdmaError with the stable Rust diagnostic and source location.
    #[staticmethod]
    fn from_json(py: Python<'_>, bytes: &[u8]) -> PyResult<Self> {
        py.detach(|| api::BasicOfdmaConfiguration::from_json(bytes))
            .map(Self)
            .map_err(basic_error)
    }

    /// Returns half-open center bounds in Hz for the widest contiguous regional default.
    ///
    /// Unsupported regions or spacings raise an input error before any session is changed.
    #[staticmethod]
    fn default_channel(region: &str, spacing_khz: u32) -> PyResult<(u32, u32)> {
        let region: api::OperatingRegion =
            serde_json::from_value(serde_json::Value::String(region.to_owned()))
                .map_err(|cause| pyo3::exceptions::PyValueError::new_err(cause.to_string()))?;
        let [first, end] = region.default_channel(super::configuration::mode(spacing_khz)?);
        Ok((first, end))
    }

    /// Plans a guarded US FM exclusion on the original Basic channel grid.
    ///
    /// # Arguments
    /// * `channel_json` - UTF-8 JSON bytes of the Basic channel object.
    /// * `guard_hz` - Additional physical protection on each side in whole Hz.
    /// # Returns
    /// Half-open excluded carrier-center bounds in Hz or None for no overlap.
    /// # Errors
    /// Raises BasicOfdmaError for conflicting bands or invalid geometry.
    #[staticmethod]
    fn plan_fm_exclusion(
        py: Python<'_>,
        channel_json: &[u8],
        guard_hz: u32,
    ) -> PyResult<Option<(u32, u32)>> {
        py.detach(|| api::BasicOfdmaConfiguration::plan_fm_exclusion(channel_json, guard_hz))
            .map(|plan| plan.map(|row| (row.centers_hz[0], row.centers_hz[1])))
            .map_err(basic_error)
    }

    /// Returns the native pilot family for an admitted loading and pattern pair.
    ///
    /// True denotes boosted pilots. A zero-loaded minislot has no pilot family.
    #[staticmethod]
    fn pilot_family(spacing_khz: u32, loading: u8, pattern: u8) -> PyResult<Option<bool>> {
        super::configuration::mode(spacing_khz)?
            .pilot_family(loading, pattern)
            .map_err(error)
    }

    /// Copies the admitted Basic input without canonicalization.
    /// # Returns
    /// Owned Python bytes, including the original formatting.
    fn original_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.0.original_bytes())
    }

    /// Reads the Rust SHA-256 digest of the retained original.
    /// # Returns
    /// Lowercase hexadecimal identifying the exact Basic bytes.
    fn original_sha256(&self, py: Python<'_>) -> String {
        py.detach(|| self.0.original_sha256())
    }

    /// Reads the canonical configuration generated at Basic admission.
    /// # Returns
    /// An independent immutable document that survives disposal of this recipe.
    fn document(&self, py: Python<'_>) -> PyDocument {
        PyDocument(py.detach(|| self.0.document().clone()))
    }

    /// Prepares a separately admitted recipe with a new scheduled IUC.
    /// # Arguments
    /// * `iuc` - Advertised scheduled-data IUC allowed by the CM's assignment.
    /// # Returns
    /// A new recipe retaining all original bytes outside the selected-IUC token.
    /// # Errors
    /// Raises BasicOfdmaError when the profile, assignment or grant cannot be admitted.
    fn with_selected_iuc(
        &self,
        py: Python<'_>,
        iuc: merlin::upstream::IntervalUsageCode,
    ) -> PyResult<Self> {
        py.detach(|| self.0.with_selected_iuc(iuc))
            .map(Self)
            .map_err(basic_error)
    }

    /// Inspects the advertised IUC without changing selection or starting a run.
    /// # Arguments
    /// * `iuc` - Advertised upstream data IUC identifier.
    /// # Returns
    /// Owned native profile and geometry snapshot.
    /// # Errors
    /// Raises BasicOfdmaError when Rust cannot inspect the requested IUC.
    fn inspect_profile(
        &self,
        py: Python<'_>,
        iuc: merlin::upstream::IntervalUsageCode,
    ) -> PyResult<PyInspection> {
        py.detach(|| self.0.inspect_profile(iuc))
            .map(PyInspection)
            .map_err(basic_error)
    }
}

/// Returns the native interpretation of one Basic burst profile.
#[pyclass(frozen, module = "merlin.upstream", name = "BasicProfileInspection")]
pub(crate) struct PyInspection(pub(super) api::BasicProfileInspection);

#[pymethods]
impl PyInspection {
    /// Serializes the immutable inspection through its bounded scientific owner.
    /// # Returns
    /// UTF-8 JSON with native span roles, physical coordinates and logical groups.
    /// # Errors
    /// Preserves the public upstream serialization or output-limit error.
    fn to_json(&self, py: Python<'_>) -> PyResult<String> {
        py.detach(|| self.0.to_json()).map_err(error)
    }
}

/// Registers the immutable Basic contracts on the real native upstream namespace.
/// # Arguments
/// * `module` - Private upstream extension module backing merlin.upstream.
/// # Returns
/// Unit following successful PyO3 registration.
/// # Errors
/// Propagates Python type or module registration failures.
pub(super) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let exception = module.py().get_type::<BasicOfdmaError>();
    exception.setattr("__module__", "merlin.upstream")?;
    module.add("BasicOfdmaError", exception)?;
    module.add_class::<PyBasic>()?;
    module.add_class::<PyInspection>()
}
