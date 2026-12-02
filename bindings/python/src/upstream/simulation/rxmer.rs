/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Read-only inspection of the configured upstream input via the existing session lease.
use super::*;

#[pymethods]
impl PySimulation {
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
