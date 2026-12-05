/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Thin native access to the Rust-owned synthetic CCAP RxMER generator.
use super::error;
use merlin::upstream::inputs::{SyntheticRxmerCapture, MAX_SYNTHETIC_RXMER_REQUEST_BYTES};
use pyo3::{prelude::*, types::PyBytes};

/// Owns a generated CMTS RxMER capture and its native export data.
#[pyclass(
    from_py_object,
    frozen,
    module = "merlin.upstream",
    name = "SyntheticRxmerCapture"
)]
#[derive(Clone)]
struct PySyntheticRxmerCapture(SyntheticRxmerCapture);

#[pymethods]
impl PySyntheticRxmerCapture {
    /// Rust-owned request byte limit, independent of wire/artifact sizes.
    #[classattr]
    const MAX_REQUEST_BYTES: usize = MAX_SYNTHETIC_RXMER_REQUEST_BYTES;

    /// Generates an owned synthetic artifact through shared Rust validation.
    ///
    /// Args:
    ///     request: UTF-8 request JSON; bounded before parsing in Rust.
    /// Returns:
    ///     An immutable artifact without file I/O, measurement or simulation.
    /// Raises:
    ///     ApiError: Shared syntax, domain, unsupported-profile or resource errors.
    #[staticmethod]
    fn from_json(py: Python<'_>, request: &str) -> PyResult<Self> {
        py.detach(|| SyntheticRxmerCapture::from_json(request))
            .map(Self)
            .map_err(error)
    }

    /// Designs one upstream synthetic file through the shared Rust effect owner.
    ///
    /// Args:
    ///     request: Bounded version-1 upstream design envelope JSON.
    /// Returns:
    ///     Immutable binary/provenance, preserving missing physical carriers.
    /// Raises:
    ///     ApiError: Shared input, effect, conversion and resource failures.
    #[staticmethod]
    fn design_from_json(py: Python<'_>, request: &str) -> PyResult<Self> {
        py.detach(|| SyntheticRxmerCapture::design_from_json(request))
            .map(Self)
            .map_err(error)
    }

    /// Materializes exported values into a new validated synthetic configuration.
    ///
    /// Args:
    ///     document: Existing upstream configuration, retained unchanged.
    /// Returns:
    ///     A new idle document with one explicit synthetic RxMER target.
    /// Raises:
    ///     ApiError: Grid, coverage or admitted channel-combination failures.
    fn apply_to_configuration(
        &self,
        py: Python<'_>,
        document: &super::document::PyDocument,
    ) -> PyResult<super::document::PyDocument> {
        py.detach(|| self.0.apply_to_configuration(&document.0))
            .map(super::document::PyDocument)
            .map_err(error)
    }

    /// Return an editable JSON design bound to one admitted synthetic source.
    /// Source identity, grid and floating-point readings are owned by Rust.
    #[staticmethod]
    fn configuration_source_design(
        py: Python<'_>,
        document: &super::document::PyDocument,
        source_id: u64,
    ) -> PyResult<String> {
        py.detach(|| SyntheticRxmerCapture::configuration_source_design(&document.0, source_id))
            .map_err(error)
    }

    /// Preview the bounded native dB readings for a source-bound design.
    /// Missing bins remain None. Invalid or unsupported designs raise ApiError.
    #[staticmethod]
    fn source_design_readings(py: Python<'_>, design: &str) -> PyResult<Vec<Option<f64>>> {
        py.detach(|| SyntheticRxmerCapture::source_design_readings(design))
            .map_err(error)
    }

    /// Return an edited configuration with other sources and playback policy intact.
    /// Rejects a stale source binding, invalid recipe or incompatible geometry.
    #[staticmethod]
    fn apply_to_configuration_source(
        py: Python<'_>,
        document: &super::document::PyDocument,
        source_id: u64,
        design: &str,
    ) -> PyResult<super::document::PyDocument> {
        py.detach(|| {
            SyntheticRxmerCapture::apply_to_configuration_source(&document.0, source_id, design)
        })
        .map(super::document::PyDocument)
        .map_err(error)
    }

    /// Copies standard-format binary bytes into an independently owned value.
    ///
    /// Returns:
    ///     Immutable bytes surviving this artifact; keep the provenance sidecar.
    fn original_bytes(&self, py: Python<'_>) -> Py<PyBytes> {
        PyBytes::new(py, self.0.capture().original_bytes()).unbind()
    }

    /// Copies the Rust-generated synthetic provenance and conversion summary.
    ///
    /// Returns:
    ///     Owned JSON with the original request, binary hash and synthetic origin.
    /// Raises:
    ///     ApiError: Shared serialization or artifact-size errors.
    fn to_json(&self, py: Python<'_>) -> PyResult<String> {
        py.detach(|| self.0.to_json()).map_err(error)
    }
}

/// Registers the real native generator without constructing or running anything.
///
/// # Arguments
/// * `module` - Existing upstream namespace in the one native distribution.
///
/// # Returns
/// Unit after adding the immutable generator wrapper.
///
/// # Errors
/// Propagates Python registration/allocation errors.
pub(super) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PySyntheticRxmerCapture>()
}
