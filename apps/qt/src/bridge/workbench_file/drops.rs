/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Single-flight, direction-guarded publication of native measurement drops.
use super::{
    bridge, drop_batch, drop_downstream, recovery, WorkbenchFileRust, MAX_SAVE_OPTIONS_PACKET_BYTES,
};
use crate::downstream::workbench::{project_load::PreparedProject, session};
use crate::shell::{
    admit_task, bounded_channel, run_task, ApplicationSessions, DeliveryReceiver, Direction,
    ProjectSnapshot, Retained, RetainedResources,
};
use crate::upstream::workbench::{MeasurementProject, Model};
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use merlin::common::{
    admission::{AdmissionIssue, AdmissionStage, MeasurementKind, MAX_CAPTURES},
    Project,
};
use serde_json::{json, Value};
use std::{
    pin::Pin,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::TryRecvError,
        Arc,
    },
};

/// A batch produces exactly one guarded handoff to the GUI.
const COMPLETION_SLOTS: usize = 1;
/// Maximum UTF-8 bytes in one URI carried from the shell.
const MAX_URI_BYTES: usize = 8192;

/// Project revision and single bounded worker completion for a drop gesture.
pub(super) struct Job {
    receiver: DeliveryReceiver<Result<Product, String>>,
    expected: ProjectSnapshot,
    cancel: Arc<AtomicBool>,
}
/// One project mutation and the terminal dispositions of all its members.
struct Product {
    candidate: Candidate,
    report: Retained<Value>,
    paths: crate::shell::InputPaths,
    previous_paths: Box<Retained<Vec<crate::shared::update_recovery::OriginalPath>>>,
}
/// Prepared original-preserving editing state for exactly one destination.
enum Candidate {
    Unchanged,
    Downstream(Box<PreparedProject>),
    Upstream(Box<MeasurementProject>),
}
/// Immutable source guards copied off the GUI before reading or decoding.
#[expect(
    clippy::large_enum_variant,
    reason = "The bounded handoff owns its inline snapshot without an additional heap allocation."
)]
enum Target {
    Downstream(
        session::SectionSnapshot,
        session::Snapshot,
        Box<Retained<Vec<u8>>>,
    ),
    Upstream(Option<crate::upstream::ProjectSource>),
}

impl WorkbenchFileRust {
    fn start_drop(
        &mut self,
        up: &mut Model,
        us: bool,
        urls: Vec<String>,
        options: Vec<u8>,
    ) -> Result<Value, String> {
        let app = self.context.application.clone();
        let direction = if us {
            Direction::Upstream
        } else {
            Direction::Downstream
        };
        if self.dropping.is_some()
            || self.loader.is_loading()
            || self.intent.is_some()
            || self.recovery.is_some()
            || app.active().is_some()
            || app.selected_direction() != direction
        {
            return Err("Finish the current operation before dropping files.".into());
        }
        if urls.is_empty()
            || urls.len() > MAX_CAPTURES
            || urls.iter().any(|url| url.len() > MAX_URI_BYTES)
        {
            return Err("The file count or local URL length exceeds the drop budget.".into());
        }
        let target = if us {
            Target::Upstream(up.recovery_source()?)
        } else {
            Target::Downstream(
                session::saved_sections(&self.context),
                session::snapshot(&self.context),
                recovery::admit_options(options, app.budget())?,
            )
        };
        let expected = app.snapshot(direction);
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let (sender, receiver) =
            bounded_channel(app.budget(), COMPLETION_SLOTS).map_err(|e| format!("{e:?}"))?;
        let delivery = sender.reserve().map_err(|e| format!("{e:?}"))?;
        let budget = app.budget().clone();
        let url_bytes = urls.capacity() * std::mem::size_of::<String>()
            + urls.iter().map(String::capacity).sum::<usize>();
        let urls = budget
            .reserve_resources(RetainedResources {
                payload_bytes: url_bytes,
                ..Default::default()
            })
            .map_err(|e| format!("{e:?}"))?
            .retain(urls);
        let task = admit_task(&budget, move || {
            let (urls, _guard) = urls.into_parts();
            let result = prepare(&app, target, expected, urls, &flag);
            let _ = delivery.send(result);
        })
        .map_err(|e| format!("{e:?}"))?;
        std::thread::Builder::new()
            .name("merlin-pnm-admission".into())
            .spawn(move || run_task(task))
            .map_err(|e| e.to_string())?;
        self.dropping = Some(Job {
            receiver,
            expected,
            cancel,
        });
        Ok(json!({"pending":true,"stage":AdmissionStage::Received}))
    }

    fn poll_drop(&mut self, up: &mut Model) -> Result<Value, String> {
        let Some(job) = &self.dropping else {
            return Ok(json!({}));
        };
        let received = match job.receiver.try_recv() {
            Ok(v) => Some(v.into_parts()),
            Err(TryRecvError::Empty) => return Ok(json!({"pending":true})),
            Err(TryRecvError::Disconnected) => None,
        };
        let job = self.dropping.take().ok_or("Missing measurement drop")?;
        if job.cancel.load(Ordering::Relaxed) {
            return Ok(json!({"cancelled":true}));
        }
        let (product, _guard) = received.ok_or("Measurement worker disconnected")?;
        let product = product?;
        let app = &self.context.application;
        let target = job.expected.key.direction;
        if self.loader.is_loading()
            || self.intent.is_some()
            || self.recovery.is_some()
            || app.active().is_some()
            || app.snapshot(target) != job.expected
            || app.selected_direction() != target
        {
            return Err(
                "The drop target changed. Drop the files again on the intended tab.".into(),
            );
        }
        let mut result = json!({"members":product.report.value()});
        let app = app.clone();
        app.commit_drop_paths(product.paths, product.previous_paths.value(), || {
            match product.candidate {
                Candidate::Unchanged => {}
                Candidate::Upstream(candidate) => {
                    up.install_drop(job.expected, *candidate)?;
                }
                Candidate::Downstream(candidate) => {
                    let a = candidate.adopt_transaction(&self.context, |ready| {
                        app.configure_downstream_if(job.expected.key, ready)
                            .map_err(|e| format!("{e:?}"))
                    })?;
                    result["downstream"] = a.metadata.value().clone();
                }
            }
            Ok(())
        })?;
        Ok(result)
    }
}

fn prepare(
    app: &ApplicationSessions,
    target: Target,
    guard: ProjectSnapshot,
    urls: Vec<String>,
    cancel: &AtomicBool,
) -> Result<Product, String> {
    let previous_paths = app.snapshot_input_paths()?;
    let (batch, candidate) = match target {
        Target::Downstream(sections, snapshot, options) => {
            let (mut project, options) = drop_downstream::project(options.value(), sections)?;
            let (inputs, tolerances) = drop_downstream::inventory(&project)?;
            let initialized = !project.sections.is_empty()
                || project.transmission != merlin::downstream::TransmissionSettings::default();
            let batch = drop_batch::prepare(
                Direction::Downstream,
                urls,
                inputs,
                tolerances,
                None,
                cancel,
                |m| {
                    if initialized {
                        drop_downstream::check_grid(&project.transmission, m)?;
                    }
                    Ok(())
                },
            )?;
            if !initialized {
                if let Some(grid) = batch.inputs.first().and_then(|m| m.grid()) {
                    use merlin::downstream::SubcarrierSpacing;
                    if let Some(spacing) = [SubcarrierSpacing::Khz25, SubcarrierSpacing::Khz50]
                        .into_iter()
                        .find(|s| s.frequency_hz() == grid.spacing_hz)
                    {
                        project.transmission.subcarrier_spacing = spacing;
                    }
                }
            }
            for input in &batch.inputs[batch.previous..] {
                drop_downstream::append(&mut project, input)?;
            }
            let candidate = if batch.inputs.len() > batch.previous {
                Candidate::Downstream(Box::new(PreparedProject::for_drop(
                    project, &options, app, guard, snapshot,
                )?))
            } else {
                Candidate::Unchanged
            };
            (batch, candidate)
        }
        Target::Upstream(source) => {
            let doc = source.map(|source| source.document()).transpose()?;
            let project = doc
                .as_deref()
                .map(Project::from_bytes)
                .transpose()
                .map_err(|e| e.to_string())?;
            let inputs = project
                .as_ref()
                .map(Project::measurements)
                .transpose()
                .map_err(|e| e.to_string())?
                .unwrap_or_default();
            let base = project.as_ref().and_then(|p| {
                if p.is_measurement_project() {
                    p.measurement_base()
                } else {
                    Some(p.original_document())
                }
            });
            let base_project = base
                .map(Project::from_bytes)
                .transpose()
                .map_err(|e| e.to_string())?;
            let measured = base_project
                .as_ref()
                .and_then(Project::measured_document)
                .map(merlin::upstream::inputs::MeasuredExperiment::from_json)
                .transpose()
                .map_err(|e| e.to_string())?;
            let sim = base_project
                .as_ref()
                .map(Project::upstream_simulation)
                .transpose()
                .map_err(|e| e.to_string())?;
            let batch = drop_batch::prepare(
                Direction::Upstream,
                urls,
                inputs,
                (0, 0),
                measured.as_ref(),
                cancel,
                |m| {
                    if m.kind == MeasurementKind::MeasuredPlan && base.is_some() {
                        return Err(AdmissionIssue::new("Existing configuration","measured.configuration","Restart the upstream Workbench before installing a different measured plan."));
                    }
                    if let Some(config) = sim.as_ref().and_then(|s| s.document()) {
                        merlin::common::admission::check_configuration(m, config)?;
                    }
                    Ok(())
                },
            )?;
            let candidate = if batch.inputs.len() > batch.previous {
                Candidate::Upstream(Box::new(MeasurementProject::from_drop(
                    &batch.inputs,
                    base,
                    app.budget(),
                )?))
            } else {
                Candidate::Unchanged
            };
            (batch, candidate)
        }
    };
    let reports = Value::Array(batch.reports);
    let resources = crate::downstream::inputs::retention::json_children(&reports)?;
    let report = app
        .budget()
        .reserve_resources(resources)
        .map_err(|e| format!("{e:?}"))?
        .retain(reports);
    let mut originals = previous_paths.value().clone();
    for path in batch.paths {
        let ds = guard.key.direction == Direction::Downstream;
        if let Some(record) = originals.iter_mut().find(|r| r.path == path) {
            record.downstream |= ds;
            record.upstream |= !ds;
        } else {
            originals.push(crate::shared::update_recovery::OriginalPath {
                path,
                downstream: ds,
                upstream: !ds,
            });
        }
    }
    Ok(Product {
        candidate,
        report,
        paths: app.prepare_input_paths(originals)?,
        previous_paths,
    })
}

impl bridge::WorkbenchFile {
    /// Starts asynchronous admission against the selected Qt session.
    /// # Safety
    /// Qt supplies the live, exclusively borrowed upstream QObject on its GUI thread.
    pub unsafe fn drop_files(
        mut self: Pin<&mut Self>,
        target: *mut bridge::UpstreamSession,
        us: bool,
        urls: &QString,
        options: &QString,
    ) -> QString {
        if urls.len() as usize > MAX_CAPTURES * MAX_URI_BYTES
            || options.len() as usize > MAX_SAVE_OPTIONS_PACKET_BYTES
        {
            return recovery::response(Err("Drop packet exceeds the input limit.".into()));
        }
        // SAFETY: Synchronous Qt borrow only; workers retain independent Rust owners.
        recovery::response(unsafe {
            recovery::with_target(&mut self.as_mut().rust_mut(), target, |file, up| {
                let paths = serde_json::from_str(&urls.to_string()).map_err(|e| e.to_string())?;
                file.start_drop(up, us, paths, options.to_string().into_bytes())
            })
        })
    }
    /// Publishes completed candidates after rechecking the captured revision.
    /// # Safety
    /// Qt supplies the same live upstream QObject on its GUI thread.
    pub unsafe fn poll_drop_files(
        mut self: Pin<&mut Self>,
        target: *mut bridge::UpstreamSession,
    ) -> QString {
        // SAFETY: No QObject pointer escapes this synchronous GUI-thread call.
        recovery::response(unsafe {
            recovery::with_target(
                &mut self.as_mut().rust_mut(),
                target,
                WorkbenchFileRust::poll_drop,
            )
        })
    }
    /// Cancels pending admission, including an already prepared unpublished candidate.
    pub fn cancel_drop_files(&self) {
        if let Some(job) = &self.rust().dropping {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests;
