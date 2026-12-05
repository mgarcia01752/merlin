/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Owned native upstream comparison history. Python never resamples receiver data.
use super::{api, error, reports::PyBatchReport};
use pyo3::{prelude::*, types::PyList};

/// Keeps native per-IUC performance summaries for comparing retained runs.
///
/// max_runs limits the number of terminal reports. max_bytes limits their total
/// native storage, including reserved entry slots. Both default to native limits.
/// Construction raises ApiError for an unsupported or insufficient budget.
#[pyclass(name = "IucPerformanceHistory", module = "merlin.upstream")]
pub(crate) struct PyHistory(api::IucPerformanceHistory);

#[pymethods]
impl PyHistory {
    /// Opens an empty history with explicit count and aggregate byte ceilings.
    /// Both ceilings are bounded by the Rust public API. Invalid limits raise ApiError.
    #[new]
    #[pyo3(signature=(max_runs=api::MAX_IUC_HISTORY_RUNS, max_bytes=api::MAX_IUC_HISTORY_BYTES))]
    fn new(max_runs: usize, max_bytes: usize) -> PyResult<Self> {
        api::IucPerformanceHistory::new(max_runs, max_bytes)
            .map(Self)
            .map_err(error)
    }

    /// Copies a usable completed or partial result under a unique session and run token.
    /// The original report can be dropped immediately. Rejected admission changes no history.
    fn add(
        &mut self,
        py: Python<'_>,
        session_id: u64,
        run_token: u64,
        report: &PyBatchReport,
    ) -> PyResult<()> {
        py.detach(|| self.0.add(session_id, run_token, &report.0))
            .map_err(error)
    }

    /// Lists session/run keys in admission order without copying carrier observations.
    /// Use compare for the measurements and whole-run counters of the selected entries.
    fn entries(&self) -> Vec<(u64, u64)> {
        self.0
            .entries()
            .iter()
            .map(|entry| (entry.session_id, entry.run_token))
            .collect()
    }

    /// Reads the original retained measurements, including baseband-only and decoder-only runs.
    /// # Arguments
    /// * `session_id` - Owning application session, first in each entries() key.
    /// * `run_token` - Execution within that session, second in the key.
    /// # Returns
    /// An owned dictionary including the observed carrier indices and whole-run counters.
    /// # Errors
    /// An unknown (session_id, run_token) raises ApiError with field iuc_history.unknown_run.
    fn entry(&self, py: Python<'_>, session_id: u64, run_token: u64) -> PyResult<Py<PyAny>> {
        let text = py
            .detach(|| -> api::ApiResult<String> {
                let record = self
                    .0
                    .entries()
                    .iter()
                    .find(|entry| entry.session_id == session_id && entry.run_token == run_token)
                    .ok_or(api::PhyError::InvalidInput {
                        field: "iuc_history.unknown_run",
                    })?;
                Ok(serde_json::to_string(record)?)
            })
            .map_err(error)?;
        crate::object_from_json(py, &text)
    }

    /// Bytes charged for the native collection, reserved entry slots and retained observations.
    /// Python-owned query results have separate lifetimes.
    #[getter]
    fn retained_bytes(&self) -> usize {
        self.0.retained_bytes()
    }

    /// Returns the Rust compatibility decision, reasons and original per-run measurements.
    /// Requires unique (session_id, run_token) keys. Incompatible groups have no overlay series.
    fn compare(&self, py: Python<'_>, selection: &Bound<'_, PyList>) -> PyResult<Py<PyAny>> {
        if selection.len() > api::MAX_IUC_HISTORY_RUNS {
            return Err(error(api::PhyError::InvalidInput {
                field: "iuc_history.selection",
            }));
        }
        let keys = selection.extract::<Vec<(u64, u64)>>()?;
        let text = py
            .detach(|| -> api::ApiResult<String> {
                Ok(serde_json::to_string(&self.0.compare(&keys)?)?)
            })
            .map_err(error)?;
        crate::object_from_json(py, &text)
    }

    /// Removes the named run. Returns False for a key absent from this collection.
    fn remove(&mut self, session_id: u64, run_token: u64) -> bool {
        self.0.remove(session_id, run_token)
    }

    /// Releases all retained reports. Reserved entry slots remain charged after clear().
    fn clear(&mut self) {
        self.0.clear();
    }
}
