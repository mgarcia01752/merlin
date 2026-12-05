/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Native Python ownership of the immutable upstream configured-source export.
use super::{document::PyDocument, error, measured_experiment::PyMeasuredExperiment};
use merlin::upstream::inputs::ConfiguredRxmerExport;
use pyo3::{prelude::*, types::PyBytes};
use std::{path::Path, sync::atomic::AtomicBool};

/// Holds a configured upstream RxMER export prepared by the native PNM encoder.
#[pyclass(frozen, module = "merlin.upstream", name = "ConfiguredRxmerExport")]
struct PyConfiguredRxmerExport(ConfiguredRxmerExport);

#[pymethods]
impl PyConfiguredRxmerExport {
    /// Prepare one accepted PNM input by stable source ID, including any applied derivative.
    /// Invalid associations, absent sources and stale input witnesses raise ApiError.
    #[staticmethod]
    fn from_measured(
        py: Python<'_>,
        plan: &PyMeasuredExperiment,
        source_id: u64,
    ) -> PyResult<Self> {
        py.detach(|| ConfiguredRxmerExport::from_measured(&plan.0, source_id))
            .map(Self)
            .map_err(error)
    }

    /// Encode a native synthetic source's materialized physical grid without running the PHY.
    /// Unrepresentable readings and unavailable sources raise ApiError.
    #[staticmethod]
    fn from_configuration(py: Python<'_>, document: &PyDocument, source_id: u64) -> PyResult<Self> {
        py.detach(|| ConfiguredRxmerExport::from_configuration(&document.0, source_id))
            .map(Self)
            .map_err(error)
    }

    /// Return owned bytes of the complete header and quantized carrier readings.
    fn binary(&self, py: Python<'_>) -> Py<PyBytes> {
        PyBytes::new(py, self.0.binary()).unbind()
    }

    /// Return the exact UTF-8 provenance record published alongside the binary.
    fn sidecar(&self) -> &str {
        self.0.sidecar()
    }

    /// Publish both artifacts at new paths. An existing destination or I/O failure raises ApiError.
    fn save(&self, py: Python<'_>, destination: &str) -> PyResult<()> {
        py.detach(|| self.0.save(Path::new(destination), &AtomicBool::new(false)))
            .map_err(crate::rxmer_export::export_error)
    }
}

/// Registers the immutable configured-source export on the real upstream module.
pub(super) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyConfiguredRxmerExport>()
}
