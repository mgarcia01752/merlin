/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Qt lifecycle adapter for the existing Rust closed-loop engine.
use crate::downstream::common::constants::MAX_RECEIVER_OPTIONS_DOCUMENT_BYTES;
use crate::downstream::simulation::closed_loop as model;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use merlin::downstream::{TransmissionConfiguration, MAX_TRANSMISSION_DOCUMENT_BYTES};
#[cxx_qt::bridge]
pub mod bridge {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Carries Qt UTF-16 text across the native bridge.
        type QString = cxx_qt_lib::QString;
    }
    extern "RustQt" {
        /// Accepts downstream execution commands and exposes progress and results to QML.
        #[qobject]
        #[qml_element]
        type ClosedLoop = super::ClosedLoopRust;
        /// Validates accepted input changes, cancelling stale work.
        /// # Arguments
        /// * `settings` - Accepted OCD JSON, at most 4096 bytes.
        /// # Returns
        /// Bounded next-run readiness and progress state.
        #[qinvokable]
        fn configure(self: Pin<&mut ClosedLoop>, settings: &QString) -> QString;
        /// Previews or applies a bounded execution entry to the selected downstream profiles.
        #[qinvokable]
        fn execution_control(self: Pin<&mut ClosedLoop>, entry: &QString, apply: bool) -> QString;
        /// Submit an isolated Setup draft. Rust validates every selected profile.
        #[qinvokable]
        fn execution_setup(self: Pin<&mut ClosedLoop>, entry: &QString, apply: bool) -> QString;
        /// Discard a closed Setup editor's draft and pending admission.
        #[qinvokable]
        fn cancel_execution_setup(self: Pin<&mut ClosedLoop>);
        /// Polls the admitted profile plan and actual downstream progress.
        #[qinvokable]
        fn execution_status(self: Pin<&mut ClosedLoop>) -> QString;
        /// Accepts receiver/run options atomically through shared Rust validation.
        /// # Arguments
        /// * `options` - Finite receiver/iteration/duration/runtime JSON.
        /// * `settings` - Accepted OCD JSON.
        /// # Returns
        /// Empty on success; an error preserves accepted receiver options.
        #[qinvokable]
        fn apply(self: Pin<&mut ClosedLoop>, options: &QString, settings: &QString) -> QString;
        /// Returns accepted channel gain on the OCD grid without starting simulation.
        /// # Arguments
        /// * `settings` - Accepted OCD JSON, at most4096 bytes.
        /// # Returns
        /// At most1024 chart groups or an empty chart with optional known-code help.
        #[qinvokable]
        fn channel_preview(self: &ClosedLoop, settings: &QString) -> QString;
        /// Project a response design from the accepted DS profile and original capture.
        #[qinvokable]
        fn channel_design(self: &ClosedLoop, document: &QString) -> QString;
        /// Returns known guidance from the last Apply failure, without changing settings.
        /// # Returns
        /// Bounded diagnostic JSON or null for an unclassified error.
        #[qinvokable]
        fn admission_help(self: &ClosedLoop) -> QString;
        /// Restores already validated project receiver/comparison choices.
        /// # Arguments
        /// * `options` - Saved receiver options or null.
        /// * `verified` - Saved independent comparison acceptance.
        /// * `settings` - Restored OCD JSON.
        #[qinvokable]
        fn restore(
            self: Pin<&mut ClosedLoop>,
            options: &QString,
            verified: bool,
            settings: &QString,
        );
        /// Enables independent recovered-source comparison for the next run.
        #[qinvokable]
        fn verify(self: Pin<&mut ClosedLoop>);
        /// Starts one frozen closed-loop worker when the full request is ready.
        #[qinvokable]
        fn start(self: Pin<&mut ClosedLoop>);
        /// Requests cooperative cancellation, preserving actual partial results.
        #[qinvokable]
        fn stop(self: &ClosedLoop);
        /// Pauses/resumes the same scientific session at step boundaries.
        #[qinvokable]
        fn pause(self: &ClosedLoop);
        /// Drains completion and returns bounded progress/results metadata.
        /// # Returns
        /// Status JSON excluding full sample/constellation arrays.
        #[qinvokable]
        fn poll(self: Pin<&mut ClosedLoop>) -> QString;
    }
}
/// GUI-thread lifecycle owner; worker jobs use frozen scientific snapshots.
pub struct ClosedLoopRust {
    context: crate::downstream::workbench::session::Context,
    pub(crate) model: Option<Box<model::Model>>,
    admission_failure: crate::shared::worker_failure::WorkerFailure,
}
impl Default for ClosedLoopRust {
    /// Creates controls on the canonical host, with an explicit unavailable state.
    /// # Returns
    /// An admitted model, or only host references and borrowed failure text.
    fn default() -> Self {
        Self::for_context(crate::downstream::workbench::session::Context::default())
    }
}
impl ClosedLoopRust {
    /// Constructs the adapter without panicking when fixed model storage rejects.
    /// # Arguments
    /// * `context` - Exact host retained for same-host retry and prepared transfer.
    /// # Returns
    /// Thin handles; no full uncharged model is retained on failure.
    fn for_context(context: crate::downstream::workbench::session::Context) -> Self {
        let model = model::Model::for_context(context.clone()).ok();
        Self {
            context,
            model,
            admission_failure: crate::shared::worker_failure::WorkerFailure::default(),
        }
    }

    /// Retries fixed admission without changing any accepted host state.
    /// # Returns
    /// The existing/admitted owner, or None while the exact host limit rejects.
    fn ensure_model(&mut self) -> Option<&mut model::Model> {
        if self.model.is_none() {
            self.model = model::Model::for_context(self.context.clone()).ok();
        }
        self.model.as_deref_mut()
    }

    /// Projects a minimal unavailable control state without a replacement model.
    /// # Returns
    /// Static failure and false readiness; no scientific outcome is fabricated.
    fn unavailable_state() -> serde_json::Value {
        serde_json::json!({"receiver_status":"attention","verify_status":"attention",
            "reason":crate::shared::presentation::constants::RUNTIME_MODEL_ADMISSION_MESSAGE,
            "diagnostic":null,"timing":null,"busy":false,"paused":false,
            "can_start":false,"has_result":false})
    }

    /// Retains actual Apply help independently of the receiver's status owner.
    /// # Arguments
    /// * `error` - Original bounded Apply failure and optional known-code help.
    /// # Returns
    /// Admitted message, or borrowed fallback after rejected detail is disposed.
    fn admit_failure(&mut self, error: crate::downstream::help::AdmissionError) -> String {
        let failure = crate::shared::worker_failure::WorkerFailure::admit_with_fallback(
            error,
            self.context.application.budget(),
            crate::shared::presentation::constants::WORKER_FAILURE_ADMISSION_MESSAGE,
        );
        let message = failure.message().to_owned();
        self.admission_failure = failure;
        message
    }
}
impl bridge::ClosedLoop {
    /// Resolves accepted inputs and invalidates prior results.
    /// # Arguments
    /// * `settings` - Bounded OCD JSON.
    /// # Returns
    /// Next-run status, never a fabricated scientific result.
    pub fn configure(mut self: core::pin::Pin<&mut Self>, settings: &QString) -> QString {
        let mut owner = self.as_mut().rust_mut();
        let state = if let Some(model) = owner.ensure_model() {
            if settings.to_string().len() <= MAX_TRANSMISSION_DOCUMENT_BYTES {
                model.configure(&settings.to_string());
            }
            model.state()
        } else {
            ClosedLoopRust::unavailable_state()
        };
        QString::from(state.to_string())
    }
    /// Submits a bounded candidate to the native background planning worker.
    /// # Arguments
    /// * `entry` - Canonical policy, supported display units or empty for inspection.
    /// * `apply` - Install only after every selected profile is admitted.
    /// # Returns
    /// JSON snapshot with pending status, native rows or an admission error.
    pub fn execution_control(
        mut self: core::pin::Pin<&mut Self>,
        entry: &QString,
        apply: bool,
    ) -> QString {
        self.as_mut().submit_execution(entry, apply, false)
    }

    /// Submit decimal input from the shared Setup dialog using the downstream native owner.
    /// The worker plans all selected profiles under their original session generation.
    ///
    /// # Arguments
    /// * `entry` - Bounded JSON with the execution mode and optional decimal payload quantity and unit.
    /// * `apply` - Install the resulting policy on success, or keep it as a private preview.
    ///
    /// # Returns
    /// JSON with the pending state or an immediate validation error for the dialog.
    pub fn execution_setup(
        mut self: core::pin::Pin<&mut Self>,
        entry: &QString,
        apply: bool,
    ) -> QString {
        self.as_mut().submit_execution(entry, apply, true)
    }

    /// Cancel only preparation and preview data belonging to Setup.
    /// Closing the editor releases its draft and keeps the current project available for Start.
    pub fn cancel_execution_setup(mut self: core::pin::Pin<&mut Self>) {
        if let Some(model) = self.as_mut().rust_mut().ensure_model() {
            model.cancel_execution_setup();
        }
    }

    fn submit_execution(
        mut self: core::pin::Pin<&mut Self>,
        entry: &QString,
        apply: bool,
        setup: bool,
    ) -> QString {
        use crate::shared::presentation::execution::MAX_ENTRY_BYTES;
        if entry.len() > MAX_ENTRY_BYTES as isize {
            return QString::from(
                serde_json::json!({"error":"Execution entry exceeds the input limit."}).to_string(),
            );
        }
        let mut rust = self.as_mut().rust_mut();
        let response = rust.ensure_model().map_or_else(
            || serde_json::json!({"error":"Downstream simulation is unavailable."}),
            |model| {
                if setup {
                    model.execution_setup(&entry.to_string(), apply)
                } else {
                    model.execution_control(&entry.to_string(), apply)
                }
            },
        );
        QString::from(response.to_string())
    }

    /// Polls completed planning work and the active or retained selected profile.
    /// # Returns
    /// Bounded JSON with the accepted policy and native plan/progress receipts.
    pub fn execution_status(mut self: core::pin::Pin<&mut Self>) -> QString {
        let mut rust = self.as_mut().rust_mut();
        let state = rust.ensure_model().map_or_else(
            || serde_json::json!({"error":"Downstream simulation is unavailable."}),
            model::Model::execution_status,
        );
        QString::from(state.to_string())
    }

    /// Projects the current accepted channel model independently of retained runs.
    /// # Arguments
    /// * `settings` - Bounded OCD JSON; no capture arrays cross this boundary.
    /// # Returns
    /// Bounded gain viewport, or an original error with known-code contextual help.
    pub fn channel_preview(&self, settings: &QString) -> QString {
        let result = (|| {
            if settings.to_string().len() > MAX_TRANSMISSION_DOCUMENT_BYTES {
                return Err(crate::downstream::help::AdmissionError::from(
                    "Settings too large".to_string(),
                ));
            }
            let transmission = TransmissionConfiguration::from_json(
                settings.to_string().as_bytes(),
            )
            .map_err(|error| {
                crate::downstream::help::AdmissionError::from(error.message().to_owned())
            })?;
            let model =
                self.rust().model.as_deref().ok_or(
                    crate::shared::presentation::constants::RUNTIME_MODEL_ADMISSION_MESSAGE,
                )?;
            let options = model.options.clone().unwrap_or_default();
            crate::downstream::inputs::channel_model::combined_preview(
                transmission.settings(),
                &crate::downstream::workbench::session::snapshot(&self.rust().context),
                &options.channel_filter,
            )
        })();
        QString::from(result.unwrap_or_else(|error|serde_json::json!({"available":false,"points":[],"x_ticks":[],"y_ticks":[],"error":error.message,"diagnostic":error.diagnostic})).to_string())
    }
    /// Initialize or preview a bounded designer draft without starting the receiver.
    /// The immutable accepted snapshot retains the source capture throughout this query.
    pub fn channel_design(&self, document: &QString) -> QString {
        let result = if document.len() > MAX_RECEIVER_OPTIONS_DOCUMENT_BYTES as isize {
            Err("Designer request exceeds the input limit.".to_owned())
        } else {
            crate::downstream::inputs::channel_design::view(
                &crate::downstream::workbench::session::snapshot(&self.rust().context),
                &document.to_string(),
            )
        };
        QString::from(
            result
                .unwrap_or_else(|e| serde_json::json!({"error":e}))
                .to_string(),
        )
    }
    /// Applies supported receiver/run options only after validating the entire request.
    /// # Arguments
    /// * `options` - Bounded JSON options.
    /// * `settings` - Current OCD JSON.
    /// # Returns
    /// Empty on success, otherwise an admission reason.
    pub fn apply(
        mut self: core::pin::Pin<&mut Self>,
        options: &QString,
        settings: &QString,
    ) -> QString {
        if self.as_mut().rust_mut().ensure_model().is_none() {
            return QString::from(
                crate::shared::presentation::constants::RUNTIME_MODEL_ADMISSION_MESSAGE,
            );
        }
        let prepare = || -> Result<model::Options, crate::downstream::help::AdmissionError> {
            let model =
                self.rust().model.as_deref().ok_or(
                    crate::shared::presentation::constants::RUNTIME_MODEL_ADMISSION_MESSAGE,
                )?;
            if model.state()["busy"].as_bool() == Some(true) {
                return Err(
                    "Stop the simulation before changing receiver or channel settings.".into(),
                );
            }
            if options.to_string().len() > MAX_RECEIVER_OPTIONS_DOCUMENT_BYTES
                || settings.to_string().len() > MAX_TRANSMISSION_DOCUMENT_BYTES
            {
                return Err("Options too large".into());
            }
            let mut options = serde_json::from_str::<model::Options>(&options.to_string())
                .map_err(|e| e.to_string())?;
            // An already-open receiver/channel draft may predate an accepted
            // Simulation Control change. The run-policy editor owns this field.
            options.execution_policy = model
                .options
                .as_ref()
                .map(|accepted| accepted.execution_policy)
                .unwrap_or_default();
            let transmission =
                TransmissionConfiguration::from_json(settings.to_string().as_bytes())
                    .map_err(|error| error.message().to_owned())?;
            options
                .mce
                .validate()
                .map_err(crate::downstream::help::AdmissionError::classified)?;
            let inputs = crate::downstream::workbench::session::snapshot(&self.rust().context);
            options.validate(&inputs)?;
            if inputs.source.is_some() && inputs.profile.is_some() && inputs.playback.is_some() {
                model::prepare(
                    transmission.settings(),
                    &inputs,
                    &options,
                    inputs.sections(),
                )?;
            }
            Ok(options)
        };
        match prepare() {
            Ok(options) => {
                let mut owner = self.as_mut().rust_mut();
                let Some(model) = owner.model.as_deref_mut() else {
                    return QString::from(
                        crate::shared::presentation::constants::RUNTIME_MODEL_ADMISSION_MESSAGE,
                    );
                };
                let verified = model.verify;
                let accepted = model.accept_options(Some(options), verified, &settings.to_string());
                owner.admission_failure = crate::shared::worker_failure::WorkerFailure::Static("");
                QString::from(accepted.err().unwrap_or_default())
            }
            Err(error) => QString::from(self.as_mut().rust_mut().admit_failure(error)),
        }
    }
    /// Reads transient Apply help while preserving the accepted simulation state.
    /// # Returns
    /// Registered catalog metadata or null; never parses an error message for identity.
    pub fn admission_help(&self) -> QString {
        QString::from(serde_json::json!(self.rust().admission_failure.diagnostic()).to_string())
    }
    /// Restores saved receiver choices, deriving readiness from restored accepted inputs.
    /// # Arguments
    /// * `options` - Validated project options/null.
    /// * `verified` - Comparison setup.
    /// * `settings` - Restored transmission geometry.
    pub fn restore(
        mut self: core::pin::Pin<&mut Self>,
        options: &QString,
        verified: bool,
        settings: &QString,
    ) {
        if let Some(mut model) =
            crate::downstream::workbench::project_load::take(&self.rust().context, |prepared| {
                prepared.receiver.take()
            })
        {
            if model.attach_prepared(self.rust().context.clone()).is_err() {
                return;
            }
            self.as_mut().rust_mut().model = Some(model);
            return;
        }
        if options.to_string().len() > MAX_RECEIVER_OPTIONS_DOCUMENT_BYTES {
            return;
        }
        if let Ok(options) = serde_json::from_str::<Option<model::Options>>(&options.to_string()) {
            if let Some(model) = self.as_mut().rust_mut().ensure_model() {
                let _ = model.accept_options(options, verified, &settings.to_string());
            }
        }
    }
    /// Accepts independent source comparison without generating data.
    pub fn verify(mut self: core::pin::Pin<&mut Self>) {
        if let Some(model) = self.as_mut().rust_mut().ensure_model() {
            model.enable_verification();
        }
    }
    /// Starts at most one bounded Rust worker.
    pub fn start(mut self: core::pin::Pin<&mut Self>) {
        if let Some(model) = self.as_mut().rust_mut().ensure_model() {
            model.start();
        }
    }
    /// Stops active work cooperatively, including while paused.
    pub fn stop(&self) {
        if let Some(model) = self.rust().model.as_deref() {
            model.stop();
        }
    }
    /// Toggles a step-boundary pause gate without resetting the engine.
    pub fn pause(&self) {
        if let Some(model) = self.rust().model.as_deref() {
            model.pause();
        }
    }
    /// Collects bounded completion and progress metadata.
    /// # Returns
    /// JSON status and genuine decoder/comparison totals.
    pub fn poll(mut self: core::pin::Pin<&mut Self>) -> QString {
        let state = self
            .as_mut()
            .rust_mut()
            .ensure_model()
            .map_or_else(ClosedLoopRust::unavailable_state, model::Model::poll);
        QString::from(state.to_string())
    }
}

#[cfg(test)]
#[path = "closed_loop/admission_tests.rs"]
mod admission_tests;
