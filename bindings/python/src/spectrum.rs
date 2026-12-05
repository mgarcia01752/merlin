/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Native coefficient calibration and level conversion shared by both directions.
use merlin::common::WindowCalibration;
use pyo3::{exceptions::PyValueError, prelude::*};

/// Exposes gain, bin spacing and noise bandwidth computed from the actual FFT window.
///
/// Supply the waveform sample clock in complex samples per second. The requested
/// resolution bandwidth (`rbw_hz`) is in hertz and defaults to 30,000 when omitted.
/// Select the window with merlin.common.SpectrumWindow (default Hann). Only Kaiser
/// accepts `beta`, which defaults to 8.6 for that window. Invalid acquisition
/// settings raise ValueError.
#[pyclass(frozen, module = "merlin.common", name = "SpectrumCalibration")]
pub(crate) struct PySpectrumCalibration(WindowCalibration);

#[pymethods]
impl PySpectrumCalibration {
    /// Calculates the actual native calibration for a sample clock, RBW and window.
    #[new]
    #[pyo3(signature=(sample_rate_hz,*,rbw_hz=None,window="hann",beta=None))]
    fn new(
        sample_rate_hz: merlin::common::rf::SampleRateHz,
        rbw_hz: Option<merlin::common::rf::ResolutionBandwidthHz>,
        window: &str,
        beta: Option<f64>,
    ) -> PyResult<Self> {
        let settings = crate::spectrum_settings(rbw_hz, Some(window), beta)?.unwrap_or_default();
        WindowCalibration::for_acquisition(sample_rate_hz, settings)
            .map(Self)
            .map_err(|e| PyValueError::new_err(e.to_string()))
    }
    /// Returns coefficient gains, correction factors, bandwidth and FFT spacing.
    #[getter]
    fn properties(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        dictionary(py, serde_json::to_value(self.0))
    }
    /// Converts linear density to tone amplitude, tone power and additive bin power.
    fn levels(&self, py: Python<'_>, density: f64) -> PyResult<Py<PyAny>> {
        let values = self
            .0
            .levels(density)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        dictionary(py, serde_json::to_value(values))
    }
}
pub(crate) fn dictionary(
    py: Python<'_>,
    value: serde_json::Result<serde_json::Value>,
) -> PyResult<Py<PyAny>> {
    let text = value
        .map_err(|e| PyValueError::new_err(e.to_string()))?
        .to_string();
    crate::object_from_json(py, &text)
}
