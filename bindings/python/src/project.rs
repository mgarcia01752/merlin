/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Owned project handles over native Rust admission; no scientific reconstruction.
use merlin::common::{
    CombinedProject, Project, ProjectDirection, ProjectError, MAX_PROJECT_COLLECTION_COUNT,
};
use pyo3::{
    prelude::*,
    types::{PyBytes, PySequence},
};
use std::sync::Arc;

/// Shares a native saved workbench across Python project inspections.
#[pyclass(frozen, module = "merlin.common", name = "Project")]
struct PyProject(Arc<Project>);

/// Converts shared project admission failures through the direction that produced them.
/// # Arguments
/// * `cause` - Native project failure containing its original public API error.
/// # Returns
/// The direction's Python exception with its existing category and available details.
pub(crate) fn error(cause: ProjectError) -> PyErr {
    match cause {
        ProjectError::Downstream(cause) => crate::error(cause),
        ProjectError::Upstream(cause) => crate::upstream::error(cause),
    }
}
#[pymethods]
impl PyProject {
    /// Admits an owned idle project through the shared original-preserving Rust owner.
    /// # Arguments
    /// * `data` - Complete bounded legacy/downstream/upstream project JSON bytes.
    /// # Returns
    /// Independent immutable project handle; admission releases the interpreter lock.
    /// # Errors
    /// Preserves scientific, schema, integrity and resource categories from Rust.
    #[staticmethod]
    fn from_bytes(py: Python<'_>, data: &[u8]) -> PyResult<Self> {
        py.detach(|| Project::from_bytes(data))
            .map(|project| Self(Arc::new(project)))
            .map_err(error)
    }
    /// Reads one regular project file through bounded read-only Rust admission.
    /// # Arguments
    /// * `path` - Existing project path; extension does not select its direction.
    /// # Returns
    /// Owned idle project retaining exact source bytes; GIL is released for I/O/admission.
    /// # Errors
    /// Preserves native filesystem, byte-budget, schema and scientific failures.
    #[staticmethod]
    fn from_file(py: Python<'_>, path: String) -> PyResult<Self> {
        py.detach(|| Project::from_file(path))
            .map(|project| Self(Arc::new(project)))
            .map_err(error)
    }
    /// Snapshots an idle Basic-lineage simulation through the public schema-4 project writer.
    /// # Arguments
    /// * `simulation` - Accepted upstream session retaining its Basic source.
    /// # Returns
    /// Immutable Project preserving the exact recipe, generated base, Advanced edits and policies.
    /// # Errors
    /// A busy session, missing lineage or a project admission failure leaves the session intact.
    #[staticmethod]
    fn from_upstream_basic(
        py: Python<'_>,
        simulation: &crate::upstream::PySimulation,
    ) -> PyResult<Self> {
        simulation
            .basic_project(py)
            .map(|project| Self(Arc::new(project)))
    }

    /// Reads the independently admitted scientific direction without running work.
    /// # Returns
    /// The string downstream or upstream, matching the persisted direction tag.
    #[getter]
    fn direction(&self) -> &'static str {
        match self.0.direction() {
            ProjectDirection::Downstream => "downstream",
            ProjectDirection::Upstream => "upstream",
        }
    }
    /// Returns the saved directional settings using canonical wire names.
    #[getter]
    fn spectrum_analyzer(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        crate::spectrum::dictionary(py, serde_json::to_value(self.0.spectrum_analyzer()))
    }
    /// Returns a new project after native validation of the selected window.
    #[pyo3(signature=(window,*,rbw_hz=None,beta=None))]
    fn with_spectrum_analyzer(
        &self,
        py: Python<'_>,
        window: &str,
        rbw_hz: Option<merlin::common::rf::ResolutionBandwidthHz>,
        beta: Option<f64>,
    ) -> PyResult<Self> {
        let settings = crate::spectrum_settings(rbw_hz, Some(window), beta)?.unwrap_or_default();
        py.detach(|| self.0.with_spectrum_analyzer(settings))
            .map(|project| Self(Arc::new(project)))
            .map_err(error)
    }
    /// Copies complete exact originally admitted bytes, independent of project lifetime.
    /// # Returns
    /// Owned Python bytes; no original is canonicalized or overwritten.
    #[getter]
    fn original_document<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.0.original_document())
    }
    /// Serializes a bounded direction-tagged envelope without opening a destination.
    /// # Returns
    /// Owned UTF-8 JSON retaining exact embedded documents; GIL is released.
    /// # Errors
    /// Preserves Rust export size and serialization categories.
    fn to_json(&self, py: Python<'_>) -> PyResult<String> {
        py.detach(|| self.0.to_json()).map_err(error)
    }
    /// Prepares a separate idle downstream sweep through its existing public API.
    /// # Returns
    /// Owned FullLoopSweepPlan, independent of the project and other requests.
    /// # Errors
    /// Wrong direction and scientific admission failures preserve the project.
    fn downstream_plan(&self, py: Python<'_>) -> PyResult<crate::full_loop::PyFullLoopSweepPlan> {
        py.detach(|| self.0.downstream_plan())
            .map(crate::full_loop::PyFullLoopSweepPlan::from_native)
            .map_err(error)
    }
    /// Creates a separate configured idle upstream public session.
    /// # Returns
    /// Existing upstream Simulation with unchanged Busy, run and cancellation contracts.
    /// # Errors
    /// Wrong direction and scientific admission failures preserve accepted project state.
    fn upstream_simulation(&self, py: Python<'_>) -> PyResult<crate::upstream::PySimulation> {
        py.detach(|| self.0.upstream_simulation())
            .map(crate::upstream::PySimulation::from_native)
            .map_err(error)
    }
    /// Checks a bounded collection of independently admitted direction projects.
    /// # Arguments
    /// * `projects` - Sequence of at most two Project objects with distinct directions.
    /// # Returns
    /// Owned count/byte/direction dictionary derived only by Rust, without execution.
    /// # Errors
    /// Rejects excessive counts before converting elements; preserves shared Rust categories.
    #[staticmethod]
    fn collection_info(py: Python<'_>, projects: &Bound<'_, PySequence>) -> PyResult<Py<PyAny>> {
        let count = projects.len()?;
        if count > MAX_PROJECT_COLLECTION_COUNT {
            return Err(crate::error(merlin::downstream::ApiError::new(
                merlin::common::ErrorCode::ResourceLimit,
                "Project collection exceeds the direction count budget",
            )));
        }
        let owned = (0..count)
            .map(|index| {
                let item = projects.get_item(index)?;
                let project = item.extract::<PyRef<'_, Self>>()?;
                Ok(project.0.clone())
            })
            .collect::<PyResult<Vec<_>>>()?;
        let info = py
            .detach(|| Project::collection_info(&owned.iter().map(Arc::as_ref).collect::<Vec<_>>()))
            .map_err(error)?;
        let json = serde_json::to_string(&info).map_err(|cause| {
            crate::error(merlin::downstream::ApiError::new(
                merlin::common::ErrorCode::InvalidInput,
                cause.to_string(),
            ))
        })?;
        crate::object_from_json(py, &json)
    }
}
/// Native pair of immutable component handles. No scientific data crosses Python during admission.
#[pyclass(frozen, module = "merlin.common", name = "CombinedProject")]
struct PyCombinedProject(CombinedProject);

#[pymethods]
impl PyCombinedProject {
    /// Compose two admitted direction projects, retaining their original documents.
    #[new]
    fn new(py: Python<'_>, downstream: &PyProject, upstream: &PyProject) -> PyResult<Self> {
        py.detach(|| CombinedProject::new(downstream.0.clone(), upstream.0.clone()))
            .map(Self)
            .map_err(error)
    }
    /// Admit both components from bounded UTF-8 JSON bytes.
    #[staticmethod]
    fn from_bytes(py: Python<'_>, data: &[u8]) -> PyResult<Self> {
        py.detach(|| CombinedProject::from_bytes(data))
            .map(Self)
            .map_err(error)
    }
    /// Read a regular combined file using the same Rust admission rules.
    #[staticmethod]
    fn from_file(py: Python<'_>, path: String) -> PyResult<Self> {
        py.detach(|| CombinedProject::from_file(path))
            .map(Self)
            .map_err(error)
    }
    /// Return an immutable downstream Project independently of this handle.
    #[getter]
    fn downstream(&self) -> PyProject {
        PyProject(self.0.component(ProjectDirection::Downstream))
    }
    /// Return an immutable upstream Project independently of this handle.
    #[getter]
    fn upstream(&self) -> PyProject {
        PyProject(self.0.component(ProjectDirection::Upstream))
    }
    /// Return the content identity of both originally admitted documents.
    #[getter]
    fn identity(&self, py: Python<'_>) -> String {
        py.detach(|| self.0.identity())
    }
    /// Return aggregate byte accounting and the ordered pair of directions.
    #[getter]
    fn info(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let text = serde_json::to_string(self.0.info()).map_err(|cause| {
            crate::error(merlin::downstream::ApiError::new(
                merlin::common::ErrorCode::InvalidInput,
                cause.to_string(),
            ))
        })?;
        crate::object_from_json(py, &text)
    }
    /// Serialize both complete original documents without filesystem side effects.
    fn to_json(&self, py: Python<'_>) -> PyResult<String> {
        py.detach(|| self.0.to_json()).map_err(error)
    }
}
/// Registers the actual immutable native Project type; imports perform no simulation.
/// # Arguments
/// * `module` - One shared private native extension module.
/// # Returns
/// Unit after registering the conversion type.
/// # Errors
/// Propagates native Python class registration failures.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyProject>()?;
    module.add_class::<PyCombinedProject>()
}
