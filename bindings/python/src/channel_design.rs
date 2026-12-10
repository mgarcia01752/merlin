/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Frozen native Python companion for the downstream channel response designer.
use crate::{
    api, channel::PyChannelConfiguration, error, inputs::PyChannelEstimate, object_from_json,
};
use pyo3::prelude::*;

fn transport_error(cause: serde_json::Error) -> PyErr {
    error(api::ApiError::new(
        api::ErrorCode::InvalidInput,
        cause.to_string(),
    ))
}

/// Immutable downstream design with one physical carrier grid and a declared reference baseline.
#[pyclass(frozen, module = "merlin", name = "ChannelEstimateDesign")]
pub(crate) struct PyChannelEstimateDesign(api::ChannelDesignRequest);

#[pymethods]
impl PyChannelEstimateDesign {
    /// Create a unity response on an original 25 or 50 kHz downstream grid.
    /// # Arguments
    /// * `zero_frequency_hz` - RF frequency of physical carrier zero.
    /// * `first_subcarrier_index` - First physical carrier represented.
    /// * `spacing_hz` - Integer spacing in hertz.
    /// * `sample_count` - Number of consecutive original grid positions.
    /// # Returns
    /// A validated unity design with no echoes.
    /// # Errors
    /// Invalid grids raise ApiError.
    #[staticmethod]
    fn unity(
        zero_frequency_hz: u32,
        first_subcarrier_index: u16,
        spacing_hz: u32,
        sample_count: usize,
    ) -> PyResult<Self> {
        let recipe = api::ChannelDesignRequest::unity(api::FrequencyGrid {
            zero_frequency_hz,
            first_subcarrier_index,
            spacing_hz,
            sample_count,
        });
        recipe.paths().map_err(api::ApiError::from).map_err(error)?;
        Ok(Self(recipe))
    }

    /// Bind a design to an admitted original CM estimate and explicit finite FIR limits.
    /// # Arguments
    /// * `capture` - Admitted original channel estimate.
    /// * `max_delay_samples` - Maximum causal delay on the 204.8 MHz clock.
    /// * `causal_shift_samples` - Explicit delay applied before truncation.
    /// * `maximum_rms_error` - Permitted RMS complex-voltage fitting error.
    /// * `maximum_bin_error` - Largest permitted per-bin complex-voltage fitting error.
    /// # Returns
    /// An immutable recipe bound to the original grid and digest.
    /// # Errors
    /// Invalid realization limits raise ApiError.
    #[staticmethod]
    fn from_capture(
        capture: &PyChannelEstimate,
        max_delay_samples: usize,
        causal_shift_samples: usize,
        maximum_rms_error: f64,
        maximum_bin_error: f64,
    ) -> PyResult<Self> {
        api::ChannelDesignRequest::from_capture(
            &capture.0,
            max_delay_samples,
            causal_shift_samples,
            maximum_rms_error,
            maximum_bin_error,
        )
        .map(Self)
        .map_err(error)
    }

    /// Validate one versioned echo and reflection recipe without changing any accepted object.
    /// # Arguments
    /// * `data` - Complete UTF-8 recipe bytes within the Rust transport limit.
    /// # Returns
    /// A new immutable design.
    /// # Errors
    /// Invalid fields, versions and physical parameters raise ApiError.
    #[staticmethod]
    fn from_json(data: &[u8]) -> PyResult<Self> {
        api::ChannelDesignRequest::from_json(data)
            .map(Self)
            .map_err(error)
    }

    /// Read the complete preset registry including source, interpretation and editable echo rows.
    /// # Returns
    /// Independent Python records produced by Rust.
    #[staticmethod]
    fn presets(py: Python<'_>) -> PyResult<Py<PyAny>> {
        object_from_json(
            py,
            &serde_json::to_string(&api::EchoPreset::registry()).map_err(transport_error)?,
        )
    }

    /// Serialize the full versioned recipe including baseline identity and realization limits.
    /// # Returns
    /// UTF-8 JSON text accepted by from_json after encoding.
    fn to_json(&self) -> PyResult<String> {
        serde_json::to_string(&self.0).map_err(transport_error)
    }

    /// Read an independent editable copy of the accepted recipe.
    /// # Returns
    /// A typed recipe dictionary, suitable for serialization and transactional re-admission.
    #[getter]
    fn recipe(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        object_from_json(py, &self.to_json()?)
    }

    /// Inspect intended transfer, realized waveform coefficients, phase slope and fit errors.
    /// # Arguments
    /// * `capture` - Original for a measured baseline, omitted for unity.
    /// # Returns
    /// The native bounded response on the original grid, including unavailable bins.
    /// # Errors
    /// An incompatible capture, failed fit or invalid channel raises ApiError.
    #[pyo3(signature=(capture=None))]
    fn preview(&self, py: Python<'_>, capture: Option<&PyChannelEstimate>) -> PyResult<Py<PyAny>> {
        let view = py
            .detach(|| self.0.preview(capture.map(|original| &original.0)))
            .map_err(error)?;
        object_from_json(py, &serde_json::to_string(&view).map_err(transport_error)?)
    }

    /// Build executable channel settings, preserving caller-selected loss and power configuration.
    /// # Arguments
    /// * `channel` - Existing settings to carry forward, omitted for unity loss and relative power.
    /// # Returns
    /// A new ChannelConfiguration suitable for the downstream simulation API.
    /// # Errors
    /// Rejected channel settings raise ApiError.
    #[pyo3(signature=(channel=None))]
    fn build(&self, channel: Option<&PyChannelConfiguration>) -> PyResult<PyChannelConfiguration> {
        let (loss, power) = channel
            .map(|config| {
                let s = config.0.settings();
                (s.additional_loss.clone(), s.power.clone())
            })
            .unwrap_or_default();
        self.0
            .build(loss, power)
            .map(PyChannelConfiguration)
            .map_err(error)
    }
}
