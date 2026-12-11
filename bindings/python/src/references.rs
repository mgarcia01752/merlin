/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Stateless owned reference projections through the accepted public Rust namespace.
use crate::{api, controller::PyMerlin, error, object_from_json};
use merlin::common::qam::{ConstellationOrder, DecisionSegment, ReferenceAmplitude, SymbolLabel};
use pyo3::prelude::*;
/// Ideal AWGN Shannon minimum in dB for the gross bits per data cell; zero has no finite bound.
#[pyfunction]
pub(crate) fn minimum_snr_db(
    bits_per_cell: merlin::common::qam::BitsPerSymbol,
) -> Option<merlin::common::ShannonSnrDb> {
    merlin::common::minimum_snr_db(bits_per_cell)
}

fn transport_error(cause: serde_json::Error) -> api::ApiError {
    api::ApiError::new(api::ErrorCode::InvalidInput, cause.to_string())
}
/// Return normalized nearest-symbol edges from the selected native mapper.
/// An unsupported order returns None, matching the Rust reference lookup.
fn decision_edges(py: Python<'_>, edges: Option<&[api::DecisionBoundary]>) -> PyResult<Py<PyAny>> {
    let text = serde_json::to_string(&edges).map_err(|cause| error(transport_error(cause)))?;
    object_from_json(py, &text)
}

/// Looks up the original downstream mapper's unit-reference decision edges.
/// # Arguments
/// * `order` - Number of constellation symbols.
/// # Returns
/// Native edge dictionaries, or None when the mapper has no such order.
/// # Errors
/// Propagates serialization or Python allocation failures.
#[pyfunction(name = "qam_decision_boundaries")]
pub(crate) fn downstream_edges(py: Python<'_>, order: ConstellationOrder) -> PyResult<Py<PyAny>> {
    decision_edges(py, api::qam_decision_boundaries(order))
}

/// Looks up the original upstream mapper's unit-reference decision edges.
/// # Arguments
/// * `order` - Number of constellation symbols.
/// # Returns
/// Native edge dictionaries, or None when the mapper has no such order.
/// # Errors
/// Propagates serialization or Python allocation failures.
#[pyfunction(name = "qam_decision_boundaries")]
pub(crate) fn upstream_edges(py: Python<'_>, order: ConstellationOrder) -> PyResult<Py<PyAny>> {
    decision_edges(py, merlin::upstream::qam_decision_boundaries(order))
}
/// Retrieves finite unit-reference segments for the selected mapper footprint.
/// # Arguments
/// * `order` - Physical constellation size.
/// # Returns
/// Endpoint pairs, or None for an unsupported order.
#[pyfunction(name = "qam_display_segments")]
pub(crate) fn downstream_segments(order: ConstellationOrder) -> Option<Vec<DecisionSegment>> {
    merlin::downstream::qam_display_segments(order)
}

/// Retrieves finite unit-reference segments for the selected mapper footprint.
/// # Arguments
/// * `order` - Physical constellation size.
/// # Returns
/// Endpoint pairs, or None for an unsupported order.
#[pyfunction(name = "qam_display_segments")]
pub(crate) fn upstream_segments(order: ConstellationOrder) -> Option<Vec<DecisionSegment>> {
    merlin::upstream::qam_display_segments(order)
}

#[pymethods]
impl PyMerlin {
    /// Copies original label-ordered reference points through the Rust modulation owner.
    /// # Arguments
    /// * `order` - Existing physical constellation size, including control references.
    /// * `amplitude` - Positive finite known reference multiplier, default unit energy.
    /// * `start`, `count` - Original label window; zero copies up to 4096 remaining points.
    /// # Returns
    /// Owned labelled coordinates and normalization metadata; GIL released and no session run.
    /// # Errors
    /// Shared unsupported-order/label/work/amplitude/numerical failures raise ApiError.
    #[staticmethod]
    #[pyo3(signature=(order,amplitude=1.0,start=0,count=0))]
    fn constellation_reference(
        py: Python<'_>,
        order: ConstellationOrder,
        amplitude: ReferenceAmplitude,
        start: usize,
        count: usize,
    ) -> PyResult<Py<PyAny>> {
        let text = py
            .detach(|| {
                let result =
                    api::Simulation::constellation_reference(order, amplitude, start, count)?;
                serde_json::to_string(&result).map_err(transport_error)
            })
            .map_err(error)?;
        object_from_json(py, &text)
    }

    /// Queries a finite original-reference nearest-region without configuring any simulation.
    /// # Arguments
    /// * `order`, `label` - Existing physical constellation and original binary label.
    /// * `amplitude` - Explicit positive finite reference multiplier, never fitted to samples.
    /// # Returns
    /// Owned center-relative polygon, finite viewport and up to 49 labelled nearby references.
    /// # Errors
    /// Shared reference/label/amplitude/work/finite-range failures raise ApiError.
    #[staticmethod]
    #[pyo3(signature=(order,label,amplitude=1.0))]
    fn decision_region(
        py: Python<'_>,
        order: ConstellationOrder,
        label: SymbolLabel,
        amplitude: ReferenceAmplitude,
    ) -> PyResult<Py<PyAny>> {
        let text = py
            .detach(|| {
                let result = api::Simulation::decision_region(order, label, amplitude)?;
                serde_json::to_string(&result).map_err(transport_error)
            })
            .map_err(error)?;
        object_from_json(py, &text)
    }
}
