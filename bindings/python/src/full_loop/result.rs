/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Owned immutable scientific report/provenance/file-byte queries with no global result routing.
use super::*;
use pyo3::types::PyBytes;
/// Exposes the outcome, metrics and retained stages of a downstream run.
#[pyclass(from_py_object, frozen, module = "merlin", name = "FullLoopResult")]
#[derive(Clone)]
pub(super) struct PyFullLoopResult(pub(super) api::FullLoopResult);
#[pymethods]
impl PyFullLoopResult {
    /// Reads actual meaningful counters including partial or cancelled work.
    /// # Returns
    /// A native progress mapping; unavailable counters use None.
    /// # Errors
    /// Preserves Python transport or allocation failures.
    fn execution_progress(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        object_from_json(
            py,
            &serde_json::to_string(&self.0.execution_progress())
                .map_err(transport_error)
                .map_err(error)?,
        )
    }

    /// Measures the actual complete or partial result and all retained Rust inputs.
    ///
    /// # Returns
    /// Immutable target-layout metadata, including private observations/caches;
    /// this query does not run simulation or count Python-owned projections.
    ///
    /// # Errors
    /// Preserves Rust ResourceLimit on checked overflow; releases the interpreter.
    fn retained_footprint(
        &self,
        py: Python<'_>,
    ) -> PyResult<crate::retention::PyRetainedFootprint> {
        py.detach(|| self.0.retained_footprint())
            .map(crate::retention::PyRetainedFootprint)
            .map_err(error)
    }

    /// Copies full source-grid receiver performance through the public Rust observation.
    /// # Returns
    /// Owned per-carrier typed MER/power/count/ideal-capacity data, observation-window
    /// FEC/BER and whole-run unfinished totals. No source, decoder or result advances.
    /// # Errors
    /// Shared source geometry/transport failures raise ApiError; work releases the GIL.
    fn profile_performance(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let text = py
            .detach(|| {
                let report = self.0.profile_performance()?;
                serde_json::to_string(&report).map_err(transport_error)
            })
            .map_err(error)?;
        object_from_json(py, &text)
    }

    /// Inspects actual retained TX PLC messages through the public frame/MAC/descriptor owner.
    /// # Returns
    /// Owned report of at most 32 CRC-validated packets from 64 original frames, typed TLV
    /// meanings/byte offsets, original bytes and explicit actual transmission coverage.
    /// Earlier packets survive an invalid/missing later frame with a structured report issue.
    /// # Errors
    /// Shared absent-coverage/timing or transport failures raise ApiError; work releases the GIL.
    fn plc_messages(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let text = py
            .detach(|| {
                let result = self.0.plc_messages()?;
                serde_json::to_string(&result).map_err(transport_error)
            })
            .map_err(error)?;
        object_from_json(py, &text)
    }

    /// Copies the actual bounded complete/partial scientific job report without rerunning it.
    /// # Returns
    /// Owned report dictionary including real status/FEC/PRBS/settings and retained details.
    /// # Errors
    /// Preserves structured transport and Python allocation failures.
    fn report(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let text = py
            .detach(|| serde_json::to_string(self.0.report()))
            .map_err(transport_error)
            .map_err(error)?;
        object_from_json(py, &text)
    }

    /// Copies the actual whole-run source-verified payload recovery counts.
    /// # Returns
    /// Owned generated/recovered/rejected/mismatched/unrecovered word counts for this
    /// complete or partial result, independent of retained details. Rust owns the
    /// projection; no source, decoder or simulation state advances.
    /// # Errors
    /// Preserves structured transport and Python allocation failures.
    fn fec_recovery(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let text = py
            .detach(|| serde_json::to_string(&self.0.fec_recovery()))
            .map_err(transport_error)
            .map_err(error)?;
        object_from_json(py, &text)
    }
    /// Copies bounded original input identities, separate from simulated outcomes.
    /// # Returns
    /// Owned profile/measurement/H/source provenance; original file/capture bytes stay retained.
    /// # Errors
    /// Shared lookup/transport and Python allocation failures raise ApiError.
    fn input_summary(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let text = py
            .detach(|| {
                let result = self.0.inputs().summary()?;
                serde_json::to_string(&result).map_err(transport_error)
            })
            .map_err(error)?;
        object_from_json(py, &text)
    }
    /// Copies actual decoded original-file whole bytes without fill/padding or filesystem I/O.
    /// # Returns
    /// None for PRBS, or owned bytes including actual decoded errors/partial recovery.
    fn recovered_bytes(&self, py: Python<'_>) -> Option<Py<PyBytes>> {
        self.0
            .recovered_bytes()
            .map(|bytes| PyBytes::new(py, bytes).unbind())
    }
}
