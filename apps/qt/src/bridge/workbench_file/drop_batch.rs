/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Off-GUI local file reads, bounded dependency ordering and per-member admission.
use crate::shell::Direction;
use merlin::common::{admission::*, ProjectDirection};
use merlin::downstream::NamedCapture;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};

/// Result of one finite batch before any live project mutation.
pub(super) struct Batch {
    pub inputs: Vec<MeasurementInput>,
    pub previous: usize,
    pub paths: Vec<std::path::PathBuf>,
    pub reports: Vec<Value>,
}

/// Short Workbench labels for the format families reported by the native decoder.
fn kind_label(kind: MeasurementKind) -> &'static str {
    match kind {
        MeasurementKind::Profile => "Downstream modulation profile",
        MeasurementKind::ChannelEstimate => "Downstream channel estimate",
        MeasurementKind::DownstreamRxmer => "Downstream RxMER",
        MeasurementKind::Ucd => "Upstream channel descriptor (UCD)",
        MeasurementKind::AppliedBank => "CM Pre-Eq applied bank",
        MeasurementKind::UpstreamRxmer => "CMTS upstream RxMER",
        MeasurementKind::LastUpdate => "CM Pre-Eq last update",
        MeasurementKind::Ranging => "Upstream ranging command",
        MeasurementKind::MeasuredPlan => "Upstream measured experiment",
    }
}

fn rejection(
    name: &str,
    kind: Option<MeasurementKind>,
    previous: AdmissionStage,
    issue: AdmissionIssue,
) -> Value {
    json!({"file":name,"kind":kind,"kindLabel":kind.map(kind_label),"stage":AdmissionStage::Rejected,"previous_stage":previous,"issue":issue})
}

pub(super) fn prepare(
    direction: Direction,
    urls: Vec<String>,
    mut inputs: Vec<MeasurementInput>,
    tolerances: (u32, u32),
    measured: Option<&merlin::upstream::inputs::MeasuredExperiment>,
    cancel: &AtomicBool,
    check: impl Fn(&MeasurementInput) -> Result<(), AdmissionIssue>,
) -> Result<Batch, String> {
    let target = match direction {
        Direction::Upstream => ProjectDirection::Upstream,
        Direction::Downstream => ProjectDirection::Downstream,
    };
    let previous = inputs.len();
    let mut reports = Vec::new();
    let mut pending = Vec::new();
    let mut paths = Vec::new();
    let mut remaining = MAX_TOTAL_ORIGINAL_BYTES;
    for url in urls {
        if cancel.load(Ordering::Relaxed) {
            return Err("Drop cancelled.".into());
        }
        let fallback = crate::shared::project_path::from_local_uri(&url)
            .ok()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| url.chars().take(128).collect());
        let (name, bytes, original) = match crate::platform::input_file::read_original(
            &url,
            remaining.min(MAX_EMBEDDED_BYTES),
        ) {
            Ok(file) => file,
            Err(e) => {
                reports.push(rejection(
                    &fallback,
                    None,
                    AdmissionStage::Received,
                    AdmissionIssue::new("File input", "local_file", e),
                ));
                continue;
            }
        };
        remaining -= bytes.len();
        let named = match NamedCapture::new(&name, bytes) {
            Ok(n) => n,
            Err(e) => {
                reports.push(rejection(
                    &name,
                    None,
                    AdmissionStage::Received,
                    AdmissionIssue::new("Resource limit", "capture", e),
                ));
                continue;
            }
        };
        match MeasurementInput::decode(named, target) {
            Ok(m) => pending.push((m, original)),
            Err((kind, e)) => {
                let phase = if kind.is_some() {
                    AdmissionStage::Classified
                } else {
                    AdmissionStage::Decoding
                };
                reports.push(rejection(&name, kind, phase, e));
            }
        }
    }
    // Explicit replay context is checked after its physical base and before raw update records.
    pending.sort_by_key(|(m, _)| {
        (
            matches!(
                m.kind,
                MeasurementKind::LastUpdate | MeasurementKind::Ranging
            ),
            m.kind,
            m.epoch,
        )
    });
    for (m, original) in pending {
        if cancel.load(Ordering::Relaxed) {
            return Err("Drop cancelled.".into());
        }
        let name = m.delivery.name();
        let admission = check(&m)
            .and_then(|()| super::drop_downstream::check_playback_budget(&inputs, &m))
            .and_then(|()| associate_with_plan(&inputs, &m, tolerances.0, tolerances.1, measured));
        match admission {
            Ok(()) => {
                paths.push(original);
                reports.push(json!({"file":name,"kind":m.kind,"kindLabel":kind_label(m.kind),"stage":AdmissionStage::Accepted,"previous_stage":AdmissionStage::Validating}));
                inputs.push(m);
            }
            Err(e) => reports.push(rejection(name, Some(m.kind), AdmissionStage::Validating, e)),
        }
    }
    Ok(Batch {
        inputs,
        previous,
        reports,
        paths,
    })
}
