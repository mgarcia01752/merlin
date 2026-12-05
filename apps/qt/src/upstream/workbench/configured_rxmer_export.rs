/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! File delivery for the single native source identified by the configured RxMER viewer.
use super::{
    instruments::rxmer_input::selected_source_id, preparation::query::controller_query, Model,
    ObservationStatus, Pending,
};
use crate::{
    shared::{project_path, worker_controls, worker_failure::WorkerFailure},
    shell::{Direction, Retained, RetainedResources},
};
use merlin::upstream::inputs::{ConfiguredRxmerExport, MeasuredExperiment};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{mem::size_of, sync::atomic::Ordering, sync::Arc};

/// Delivers the retained optional export path or a worker failure.
pub(super) type Completion = Result<Retained<Option<project_path::ProjectPath>>, WorkerFailure>;

/// Reads the origin recorded by the configured RxMER export.
#[derive(Deserialize)]
struct Provenance<'a> {
    origin: &'a str,
}

impl Model {
    /// Exports the configured source of a previously admitted viewer observation.
    /// # Arguments
    /// * `context` - Lossless shell session, configuration, run and query identity.
    /// * `picker` - Native binary destination chooser, given the verified synthetic-origin flag.
    /// # Returns
    /// Unit after dispatch. The worker keeps the original controller until the chooser and write finish.
    /// # Errors
    /// Ambiguous, missing or stale observations and resource rejections leave the project intact.
    pub(crate) fn export_configured_rxmer(
        &mut self,
        context: &str,
        picker: impl FnOnce(bool) -> Result<Option<String>, String> + Send + 'static,
    ) -> Result<(), String> {
        self.ensure_configuration_idle()?;
        if !matches!(self.instrument_status, ObservationStatus::Ready) {
            return Err("Open a current configured RxMER view before exporting.".into());
        }
        let view = self.observation_for_context(context)?;
        let source_id = selected_source_id(&view.display.value().snapshot)
            .ok_or("Choose one configured RxMER source to export.")?;
        let expected = view.key;
        let application = self.application.clone();
        let budget = application.budget().clone();
        let cancel =
            worker_controls::cancellation(&budget).map_err(|error| format!("{error:?}"))?;
        let cancellation = Arc::clone(&cancel);
        let controller = self
            .controller
            .take()
            .ok_or("Open the upstream project first.")?;
        let task = controller_query(
            controller,
            budget,
            "merlin-configured-rxmer-export",
            move |controller, budget| {
                let result_guard = budget
                    .reserve_resources(RetainedResources {
                        payload_bytes: size_of::<Retained<Option<project_path::ProjectPath>>>(),
                        ..Default::default()
                    })
                    .map_err(|error| format!("{error:?}"))?;
                let artifact = controller
                    .inspect_with_source(|simulation, measured| {
                        if let Some(bytes) = measured {
                            let experiment = MeasuredExperiment::from_json(bytes)
                                .map_err(|error| error.to_string())?;
                            ConfiguredRxmerExport::from_measured(&experiment, source_id)
                                .map_err(|error| error.to_string())
                        } else {
                            let document = simulation
                                .document()
                                .ok_or("The configured source has no upstream document.")?;
                            ConfiguredRxmerExport::from_configuration(document, source_id)
                                .map_err(|error| error.to_string())
                        }
                    })
                    .map_err(|error| format!("{error:?}"))??;
                // These two boxed slices are the complete heap storage retained while the picker is open.
                let _artifact_guard = budget
                    .reserve_resources(RetainedResources {
                        payload_bytes: artifact
                            .binary()
                            .len()
                            .checked_add(artifact.sidecar().len())
                            .ok_or("The configured export exceeds the storage limit.")?,
                        ..Default::default()
                    })
                    .map_err(|error| format!("{error:?}"))?;
                let provenance: Provenance =
                    serde_json::from_str(artifact.sidecar()).map_err(|error| error.to_string())?;
                if cancellation.value().load(Ordering::Acquire) {
                    return Ok(result_guard.retain(None));
                }
                let Some(uri) = picker(provenance.origin == "synthetic")? else {
                    return Ok(result_guard.retain(None));
                };
                if cancellation.value().load(Ordering::Acquire) {
                    return Ok(result_guard.retain(None));
                }
                if application.snapshot(Direction::Upstream).key != expected {
                    return Err("The upstream project changed. Reopen its RxMER viewer.".into());
                }
                let mut path = url::Url::parse(&uri)
                    .map_err(|error| error.to_string())?
                    .to_file_path()
                    .map_err(|_| "Choose a local binary destination.")?;
                if path.extension().is_none() {
                    path.set_extension("bin");
                }
                let destination = project_path::admit(path, budget)?;
                match artifact.save(destination.value(), cancellation.value()) {
                    Ok(()) => Ok(result_guard.retain(Some(destination))),
                    Err(error) if error.code == "cancelled" => Ok(result_guard.retain(None)),
                    Err(error) => Err(error.to_string()),
                }
            },
        );
        match task {
            Ok((owner, receiver)) => {
                self.pending = Some(Pending::RxmerExport {
                    owner,
                    cancel,
                    receiver,
                });
                self.rxmer_export = None;
                Ok(())
            }
            Err((controller, message)) => {
                self.controller = Some(controller);
                Err(message)
            }
        }
    }

    /// Signals only this chooser/publication job and releases a previously displayed outcome.
    /// # Returns
    /// Unit. An already published pair stays saved and the worker restores the original controller.
    pub(crate) fn cancel_rxmer_export(&mut self) {
        if let Some(Pending::RxmerExport { cancel, .. }) = &self.pending {
            cancel.value().store(true, Ordering::Release);
        }
        self.rxmer_export = None;
    }

    /// Projects delivery status independently of workbench errors, source data and run state.
    pub(super) fn rxmer_export_status(&self) -> Value {
        if matches!(self.pending, Some(Pending::RxmerExport { .. })) {
            return json!({"status":"pending"});
        }
        match &self.rxmer_export {
            Some(Ok(receipt)) => match receipt.value() {
                Some(path) => json!({"status":"saved", "path":path.value().to_string_lossy()}),
                None => json!({"status":"cancelled"}),
            },
            Some(Err(error)) => json!({"status":"error", "message":error.message()}),
            None => json!({"status":"idle"}),
        }
    }
}
