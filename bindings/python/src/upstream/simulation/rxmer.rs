/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Read-only inspection of the configured upstream input via the existing session lease.
use super::*;

#[pymethods]
impl PySimulation {
    /// Inspect CM correction coefficients on the admitted physical grid before running.
    /// # Arguments
    /// * `symbol`, `plane`, `metric` - Base-grant symbol, applied/input coefficients and scalar.
    /// # Returns
    /// Native activation metadata, optional RF centers and nullable readings in metric units.
    /// # Errors
    /// Rejects unknown selectors, missing configuration or an out-of-range symbol.
    #[pyo3(signature=(symbol=0, plane="applied", metric="magnitude"))]
    fn pre_eq_response(
        &self,
        py: Python<'_>,
        symbol: usize,
        plane: &str,
        metric: &str,
    ) -> PyResult<Py<PyAny>> {
        let parse_error = |cause| error(api::ApiError::Serialization(cause));
        let plane = serde_json::from_value(plane.into()).map_err(parse_error)?;
        let metric = serde_json::from_value(metric.into()).map_err(parse_error)?;
        let snapshot = self.access_long(py, |session| {
            api::inputs::analyze_pre_eq(session, symbol, plane, metric)
        })?;
        let text = py
            .detach(|| serde_json::to_string(&snapshot))
            .map_err(parse_error)?;
        crate::object_from_json(py, &text)
    }

    /// Inspect an accepted RxMER input before running the simulated transmitter.
    ///
    /// # Arguments
    /// * `source_index` - Zero-based associated source, or None for effective playback.
    /// * `symbol` - Physical symbol in the configured base grant for playback inspection.
    ///
    /// # Returns
    /// A dictionary with original FFT-indexed dB values, optional frequencies in Hz,
    /// source identity and policy, or None when the configuration has no RxMER.
    ///
    /// # Errors
    /// Propagates native session, source-selection and playback-range errors.
    #[pyo3(signature=(source_index=None, symbol=0))]
    fn configured_rxmer(
        &self,
        py: Python<'_>,
        source_index: Option<usize>,
        symbol: usize,
    ) -> PyResult<Py<PyAny>> {
        let snapshot =
            self.access_long(py, |session| session.configured_rxmer(source_index, symbol))?;
        let text = py
            .detach(|| serde_json::to_string(&snapshot))
            .map_err(|cause| error(api::ApiError::Serialization(cause)))?;
        crate::object_from_json(py, &text)
    }
}
