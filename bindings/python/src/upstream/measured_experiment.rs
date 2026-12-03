/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Native Python ownership of immutable measured plans and source-bound edits.
use super::{api, error};
use pyo3::prelude::*;

#[pyclass(frozen, module = "merlin.upstream", name = "MeasuredExperiment")]
pub(super) struct PyMeasuredExperiment(pub(super) api::MeasuredExperiment);

#[pymethods]
impl PyMeasuredExperiment {
    /// Admit a complete measured plan or a derived plan with its original evidence.
    /// Returns an immutable object; malformed or oversized input raises ApiError.
    #[staticmethod]
    fn from_json(py: Python<'_>, document: &[u8]) -> PyResult<Self> {
        py.detach(|| api::MeasuredExperiment::from_json(document))
            .map(Self)
            .map_err(error)
    }

    /// Return a fresh editable design for the current readings of one native source ID.
    fn rxmer_source_design(&self, py: Python<'_>, source_id: u64) -> PyResult<String> {
        py.detach(|| self.0.rxmer_source_design(source_id))
            .map_err(error)
    }

    /// Admit a derived edit while preserving the input plan and original capture.
    /// Identity, source revision and physical-grid checks can raise ApiError.
    fn with_rxmer_source_design(
        &self,
        py: Python<'_>,
        source_id: u64,
        design: &str,
    ) -> PyResult<Self> {
        py.detach(|| self.0.with_rxmer_source_design(source_id, design))
            .map(Self)
            .map_err(error)
    }

    /// Return the persisted native plan document for configuration or reopening.
    fn to_json(&self, py: Python<'_>) -> PyResult<String> {
        py.detach(|| self.0.to_json()).map_err(error)
    }
}

/// Register the immutable measured-plan type on the existing upstream native module.
pub(super) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyMeasuredExperiment>()
}
