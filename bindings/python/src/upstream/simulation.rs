/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local facade/input ownership and public namespace.
 */
//! Short-held session slot, Rust worker and cooperative interpreter signal stop.
mod grid;
mod receiver_observations;
mod response;
mod rxmer;
use super::{
    api,
    configuration::{PyConfig, PyOptions},
    error,
    reports::{PyBatchReport, PyPreview},
};
use pyo3::prelude::*;
use std::{
    sync::{mpsc, Arc, Mutex},
    time::Duration,
};

/// Controls the lifecycle and progress of a running upstream experiment.
#[pyclass(
    from_py_object,
    frozen,
    module = "merlin.upstream",
    name = "RunControl"
)]
#[derive(Clone)]
pub(crate) struct PyControl(pub(crate) api::RunControl);
#[pymethods]
impl PyControl {
    /// Creates idle Rust cancellation/progress state; no worker starts.
    ///
    /// Returns a handle shareable with another Python thread.
    #[new]
    #[pyo3(signature=(cancellation=None))]
    fn new(cancellation: Option<PyRef<'_, crate::controller::PyRunControl>>) -> Self {
        let control = match cancellation {
            Some(shared) => api::RunControl::with_cancellation(shared.0.clone()),
            None => api::RunControl::new(),
        };
        Self(control)
    }
    /// Measures the existing Rust control and optional common cancellation child.
    ///
    /// # Returns
    /// Immutable payload/entry/root quantities; releases the interpreter while
    /// Rust takes short separate progress/pause locks without advancing state.
    /// Python projections and private allocator/refcount bookkeeping are excluded.
    ///
    /// # Errors
    /// Preserves structured Rust ResourceLimit and its retained_footprint field
    /// through the existing upstream domain-to-ApiError conversion.
    fn retained_footprint(
        &self,
        py: Python<'_>,
    ) -> PyResult<crate::retention::PyRetainedFootprint> {
        py.detach(|| self.0.retained_footprint())
            .map(crate::retention::PyRetainedFootprint)
            .map_err(error)
    }

    /// Requests cooperative cancellation without discarding completed science.
    ///
    /// Returns None immediately; the Rust worker observes a safe boundary.
    fn cancel(&self) {
        self.0.cancel();
    }
    /// Reads directional and optional common stop requests without changing state.
    ///
    /// # Returns
    /// True after cancellation through either handle; pause remains independent.
    fn is_cancelled(&self) -> bool {
        self.0.is_cancelled()
    }

    /// Requests a Rust safe-boundary pause; poll progress for acknowledgement.
    ///
    /// Returns None without blocking; no Python scientific state is retained.
    fn pause(&self) {
        self.0.pause();
    }
    /// Resumes the same Rust worker without resetting clocks, histories or RNG.
    ///
    /// Returns None; acknowledged pause time is excluded from execution budgets.
    fn resume(&self) {
        self.0.resume();
    }
    /// Serializes an owned current Rust progress snapshot without session access.
    ///
    /// Returns JSON; polling never drives DSP or changes any generator state.
    fn progress_json(&self) -> PyResult<String> {
        serde_json::to_string(&self.0.progress())
            .map_err(|cause| error(api::ApiError::Serialization(cause)))
    }
}

/// Owns the upstream native session accessed by Python callers.
#[pyclass(frozen, module = "merlin.upstream", name = "Simulation")]
pub(crate) struct PySimulation {
    state: Arc<Mutex<Option<api::Simulation>>>,
}

fn busy() -> api::ApiError {
    api::PhyError::Association {
        field: "session.busy",
    }
    .into()
}

/// Returns exclusive simulation ownership when a Python operation finishes.
struct SessionLease {
    state: Arc<Mutex<Option<api::Simulation>>>,
    session: Option<api::Simulation>,
}
impl Drop for SessionLease {
    fn drop(&mut self) {
        *self
            .state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = self.session.take();
    }
}

impl PySimulation {
    /// Owns an already configured idle public session without executing or rebuilding it.
    /// # Arguments
    /// * `session` - Independent public Rust session admitted by the project adapter.
    /// # Returns
    /// Native session slot with the existing Busy, cancellation and worker behavior.
    pub(crate) fn from_native(session: api::Simulation) -> Self {
        Self {
            state: Arc::new(Mutex::new(Some(session))),
        }
    }
    /// Snapshots an admitted Basic project while holding its upstream session lease.
    /// # Arguments
    /// * `py` - Calling interpreter, released while Rust exports the project.
    /// # Returns
    /// An independent schema-4 project with effective settings and Basic lineage.
    /// # Errors
    /// Competing mutations/execution report Busy and native project errors retain their category.
    pub(crate) fn basic_project(&self, py: Python<'_>) -> PyResult<merlin::common::Project> {
        py.detach(|| {
            let slot = self.state.try_lock().map_err(|_| error(busy()))?;
            let session = slot.as_ref().ok_or_else(|| error(busy()))?;
            merlin::common::Project::from_upstream_basic(session).map_err(crate::project::error)
        })
    }

    fn access<T>(
        &self,
        operation: impl FnOnce(&mut api::Simulation) -> api::ApiResult<T>,
    ) -> PyResult<T> {
        let mut slot = self.state.try_lock().map_err(|_| error(busy()))?;
        let session = slot.as_mut().ok_or_else(|| error(busy()))?;
        operation(session).map_err(error)
    }
    fn access_long<T: Send>(
        &self,
        py: Python<'_>,
        operation: impl FnOnce(&mut api::Simulation) -> api::ApiResult<T> + Send,
    ) -> PyResult<T> {
        let mut slot = self.state.try_lock().map_err(|_| error(busy()))?;
        let session = slot.as_mut().ok_or_else(|| error(busy()))?;
        py.detach(|| operation(session)).map_err(error)
    }
    fn execute(
        &self,
        py: Python<'_>,
        control: api::RunControl,
        limit: Option<merlin::common::RetainedFootprint>,
    ) -> PyResult<PyBatchReport> {
        let session = {
            self.state
                .try_lock()
                .map_err(|_| error(busy()))?
                .take()
                .ok_or_else(|| error(busy()))?
        };
        let mut lease = SessionLease {
            state: self.state.clone(),
            session: Some(session),
        };
        let (sender, receiver) = mpsc::sync_channel(1);
        let receiver = Mutex::new(receiver);
        let worker_control = control.clone();
        let worker = std::thread::spawn(move || {
            let result = match lease.session.as_mut() {
                Some(session) => match limit {
                    Some(limit) => session.run_with_control_bounded(&worker_control, limit),
                    None => session.run_with_control(&worker_control),
                },
                None => Err(api::ApiError::AdapterFailure("native session unavailable")),
            };
            drop(lease);
            let _ = sender.send(result);
        });
        loop {
            match py.detach(|| {
                receiver
                    .lock()
                    .unwrap_or_else(|poison| poison.into_inner())
                    .recv_timeout(Duration::from_millis(
                        crate::constants::WORKER_SIGNAL_POLL_MS,
                    ))
            }) {
                Ok(result) => {
                    let joined = py.detach(|| worker.join());
                    if joined.is_err() {
                        return Err(error(api::ApiError::AdapterFailure(
                            "native worker panicked",
                        )));
                    }
                    return result.map(PyBatchReport).map_err(error);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if py.check_signals().is_err() {
                        control.cancel();
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    let _ = py.detach(|| worker.join());
                    return Err(error(api::ApiError::AdapterFailure(
                        "native worker disconnected",
                    )));
                }
            }
        }
    }
}

#[pymethods]
impl PySimulation {
    /// Constructs an idle session from optional validated native run options.
    ///
    /// Returns an unconfigured controller; construction never executes a trial.
    #[new]
    #[pyo3(signature=(options=None))]
    fn new(options: Option<PyRef<'_, PyOptions>>) -> PyResult<Self> {
        let options = options.map(|value| value.0.clone()).unwrap_or_default();
        api::Simulation::new(options)
            .map(|session| Self {
                state: Arc::new(Mutex::new(Some(session))),
            })
            .map_err(error)
    }
    /// Measures the idle Rust session's actual retained payload without execution.
    ///
    /// # Returns
    /// Immutable target-layout metadata; excludes Python and allocator bookkeeping.
    ///
    /// # Errors
    /// Preserves Busy while another operation owns the session, and the Rust
    /// ResourceLimit category if checked footprint arithmetic overflows.
    fn retained_footprint(
        &self,
        py: Python<'_>,
    ) -> PyResult<crate::retention::PyRetainedFootprint> {
        self.access_long(py, |session| session.retained_footprint())
            .map(crate::retention::PyRetainedFootprint)
    }

    /// Atomically accepts `config` through the public Rust API while idle.
    ///
    /// Returns None; rejection preserves settings and competing runs report Busy.
    fn configure(&self, config: PyRef<'_, PyConfig>) -> PyResult<()> {
        self.access(|session| session.configure(config.0.clone()))
    }
    /// Admits original-preserving measured JSON through the public Rust session.
    ///
    /// Returns None while idle; invalid associations preserve accepted state and
    /// concurrent access returns Busy. Rust owns all decoding, preflight and math.
    fn configure_measured_json(&self, py: Python<'_>, bytes: &[u8]) -> PyResult<()> {
        py.detach(|| {
            self.access(|session| {
                session.configure_measured(api::MeasuredExperiment::from_json(bytes)?.admit()?)
            })
        })
    }
    /// Atomically accepts the complete Rust-parsed document and run budgets.
    ///
    /// Returns None; competing native runs return Busy and failed preparation
    /// preserves accepted settings, including unused original inventory entries.
    fn configure_document(&self, document: PyRef<'_, super::document::PyDocument>) -> PyResult<()> {
        self.access(|session| session.configure_document(document.0.clone()))
    }
    /// Accepts a validated Basic recipe and its generated policies in one idle transition.
    /// # Arguments
    /// * `basic` - Independently owned native Basic v1 configuration.
    /// # Returns
    /// None. The accepted session retains the original recipe and its canonical base.
    /// # Errors
    /// Propagates Busy or native admission errors while preserving the prior session.
    fn configure_basic(&self, py: Python<'_>, basic: &super::basic::PyBasic) -> PyResult<()> {
        self.access_long(py, |session| session.configure_basic(basic.0.clone()))
    }

    /// Prepares an independent candidate session for native grant and IUC inspection.
    /// The current session remains usable after success or failed admission.
    /// # Arguments
    /// * `basic` - Immutable Basic recipe admitted through the Rust builder.
    /// # Errors
    /// Propagates busy and configuration errors from the current session.
    fn prepare_basic(&self, py: Python<'_>, basic: &super::basic::PyBasic) -> PyResult<Self> {
        self.access_long(py, |session| session.prepare_basic(basic.0.clone()))
            .map(Self::from_native)
    }

    /// Applies deliberate Advanced edits to a session with an accepted Basic source.
    /// # Arguments
    /// * `document` - New canonical settings for the current project.
    /// * `options`, `observations` - Effective runtime and receiver budgets.
    /// # Returns
    /// None after the whole candidate is accepted, retaining its original Basic lineage.
    /// # Errors
    /// Missing lineage, busy access or invalid edits preserve the accepted configuration.
    fn configure_basic_edit(
        &self,
        py: Python<'_>,
        document: &super::document::PyDocument,
        options: &PyOptions,
        observations: &super::receiver_observations::PyReceiverObservationPolicy,
    ) -> PyResult<()> {
        self.access_long(py, |session| {
            session.configure_basic_edit(document.0.clone(), options.0.clone(), observations.0)
        })
    }

    /// Inspects an advertised IUC using the session's actual accepted settings.
    /// # Arguments
    /// * `iuc` - Advertised IUC to inspect independently of the selected grant.
    /// # Returns
    /// An owned native inspection, preserving effective loading and known or unknown RF origin.
    /// # Errors
    /// Propagates Busy, MissingSetting and native profile admission failures.
    fn inspect_profile(
        &self,
        py: Python<'_>,
        iuc: merlin::upstream::IntervalUsageCode,
    ) -> PyResult<super::basic::PyInspection> {
        self.access_long(py, |session| session.inspect_profile(iuc))
            .map(super::basic::PyInspection)
    }

    /// Reads the accepted Basic recipe and generated base without running or changing state.
    /// # Returns
    /// An independent immutable Basic source or None for other input kinds.
    /// # Errors
    /// Raises the shared Busy error during competing native work.
    fn basic_source(&self, py: Python<'_>) -> PyResult<Option<super::basic::PyBasic>> {
        self.access_long(py, |session| {
            Ok(session.basic_source().cloned().map(super::basic::PyBasic))
        })
    }

    /// Parses bounded generic US Configuration bytes and accepts them atomically.
    ///
    /// Returns None without execution; native Busy and shared Rust format/domain
    /// errors preserve the previously accepted configuration and run options.
    fn configure_json(&self, py: Python<'_>, bytes: &[u8]) -> PyResult<()> {
        self.access_long(py, |session| session.configure_json(bytes))
    }
    /// Atomically accepts finite runtime `options` through the same Rust validator.
    ///
    /// Returns None; no source is clocked and failures preserve accepted state.
    fn set_options(&self, options: PyRef<'_, PyOptions>) -> PyResult<()> {
        self.access(|session| session.set_options(options.0.clone()))
    }
    /// Plans a policy dictionary against the frozen grant and returns native scalar counts.
    /// # Arguments
    /// * `policy` - An allocation or payload policy with an exact positive requested_bits integer.
    /// # Returns
    /// A dictionary of native schedule and overhead counts, including TX duration in ns.
    /// # Errors
    /// Invalid shape, missing configuration, competing work or native resource limits.
    fn execution_plan(
        &self,
        py: Python<'_>,
        policy: &Bound<'_, pyo3::types::PyDict>,
    ) -> PyResult<Py<PyAny>> {
        let policy = crate::execution::policy(policy)?;
        let plan = self.access_long(py, |session| session.execution_plan(policy))?;
        let json = serde_json::to_string(&plan)
            .map_err(|cause| error(api::ApiError::Serialization(cause)))?;
        crate::object_from_json(py, &json)
    }
    /// Admits an independent execution intent without altering science inputs or prior results.
    /// # Arguments
    /// * `policy` - The same dictionary accepted by execution_plan.
    /// # Returns
    /// None after the native session accepts the new policy.
    /// # Errors
    /// Preserves existing options on busy, shape, or native admission failures.
    fn set_execution_policy(
        &self,
        py: Python<'_>,
        policy: &Bound<'_, pyo3::types::PyDict>,
    ) -> PyResult<()> {
        let policy = crate::execution::policy(policy)?;
        self.access_long(py, |session| session.set_execution_policy(policy))
    }
    /// Returns an owned immutable snapshot of the actual accepted runtime options.
    ///
    /// The snapshot can configure another session and survives later changes or
    /// disposal. No source is advanced; competing native runs report Busy.
    fn options(&self) -> PyResult<PyOptions> {
        self.access(|session| Ok(PyOptions(session.options().clone())))
    }
    /// Returns an owned accepted configuration or None while unconfigured.
    ///
    /// Competing runs return Busy; the immutable snapshot survives later calls.
    fn configuration(&self) -> PyResult<Option<PyConfig>> {
        self.access(|session| Ok(session.configuration().cloned().map(PyConfig)))
    }
    /// Returns the retained full source document or None for typed-only settings.
    ///
    /// No source fields or unused presets are dropped from the owned snapshot.
    fn document(&self) -> PyResult<Option<super::document::PyDocument>> {
        self.access(|session| Ok(session.document().cloned().map(super::document::PyDocument)))
    }
    /// Returns an owned Rust readiness/inventory snapshot without running work.
    ///
    /// Missing configuration and a busy native session produce structured errors.
    fn preview(&self) -> PyResult<PyPreview> {
        self.access(|session| session.preview()).map(PyPreview)
    }
    /// Runs the Rust engine with interpreter release and owned complete/partial results.
    ///
    /// Returns BatchReport. SIGINT requests cooperative stop and returns its partial
    /// report; session ownership is restored before this operation returns.
    fn run(&self, py: Python<'_>) -> PyResult<PyBatchReport> {
        self.execute(py, api::RunControl::new(), None)
    }
    /// Runs using independently shareable `control`, releasing the interpreter.
    ///
    /// Returns all completed science on cancellation; competing session calls
    /// return Busy and no Python-side numerical calculations occur.
    fn run_with_control(
        &self,
        py: Python<'_>,
        control: PyRef<'_, PyControl>,
    ) -> PyResult<PyBatchReport> {
        self.execute(py, control.0.clone(), None)
    }

    /// Bounds the future report without claiming a run ID or advancing science.
    ///
    /// # Returns
    /// Immutable Rust payload/entry/root reservation. Accepted session, old and
    /// queued owners remain separate; temporary builders/scratch have finite policies.
    ///
    /// # Errors
    /// Preserves Busy, configuration and checked ResourceLimit categories.
    fn batch_report_retained_bound(
        &self,
        py: Python<'_>,
    ) -> PyResult<crate::retention::PyRetainedFootprint> {
        self.access_long(py, |session| session.batch_report_retained_bound())
            .map(crate::retention::PyRetainedFootprint)
    }

    /// Admits retained target dimensions before the original upstream execution.
    ///
    /// # Arguments
    /// * `control` - Existing shareable direction-specific lifecycle token.
    /// * `limit` - Caller-reserved payload bytes, ordered entries and shared roots.
    ///
    /// # Returns
    /// Actual complete/partial report with capacity-controlled final storage;
    /// existing session lease, GIL release and interpreter cancellation are reused.
    ///
    /// # Errors
    /// Rust ResourceLimit before run-ID/control claim for insufficient quantities;
    /// preserves Busy, configuration and native transport errors.
    fn run_with_control_bounded(
        &self,
        py: Python<'_>,
        control: PyRef<'_, PyControl>,
        limit: &crate::retention::PyRetainedFootprint,
    ) -> PyResult<PyBatchReport> {
        self.execute(py, control.0.clone(), Some(limit.0))
    }
}

/// Registers direction controls, owned resource snapshots and the existing native session.
/// # Arguments
/// * `module` - Existing private upstream conversion namespace; registration starts no work.
/// # Returns
/// Unit after real native types are registered.
/// # Errors
/// Propagates Python type/module allocation and registration failures.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyControl>()?;
    module.add_class::<grid::PyResourceGridSnapshot>()?;
    module.add_class::<grid::PyPilotPatternSnapshot>()?;
    module.add_class::<PySimulation>()?;
    Ok(())
}
