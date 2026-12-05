/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Builds a changed copy of the current downstream project's existing editor sections.
use crate::downstream::{
    inputs::measurement_input::model::Model,
    workbench::{
        project_file::{self, Project},
        project_load::SaveOptions,
        session,
    },
};
use merlin::{
    common::{
        admission::{AdmissionIssue, MeasurementInput, MeasurementKind},
        ProjectDirection,
    },
    downstream::{NamedCapture, TransmissionSettings},
};
use serde_json::{json, Value};

pub(super) fn project(
    options: &[u8],
    sections: session::SectionSnapshot,
) -> Result<(Project, SaveOptions), String> {
    let options: SaveOptions = serde_json::from_slice(options).map_err(|e| e.to_string())?;
    let settings: TransmissionSettings =
        serde_json::from_str(&options.settings).map_err(|e| e.to_string())?;
    let project = Project {
        spectrum_analyzer: options.spectrum_analyzer,
        schema_version: crate::downstream::common::constants::WORKBENCH_SCHEMA_VERSION,
        application: "MERLIN".into(),
        transmission: settings,
        sections: (*sections).clone(),
        receiver: serde_json::from_str(&options.receiver).map_err(|e| e.to_string())?,
        comparison_enabled: options.verified,
        dark: options.dark,
    };
    Ok((project, options))
}

pub(super) fn inventory(project: &Project) -> Result<(Vec<MeasurementInput>, (u32, u32)), String> {
    let mut inputs = Vec::new();
    let mut add = |file: &Value| {
        if file.is_null() {
            return Ok(());
        }
        let (name, bytes) = project_file::decode(file)?;
        let input = NamedCapture::new(name, bytes).map_err(|e| e.to_string())?;
        inputs.push(
            MeasurementInput::decode(input, ProjectDirection::Downstream)
                .map_err(|(_, e)| e.explanation)?,
        );
        Ok::<(), String>(())
    };
    if let Some(profile) = project.sections.get("profile") {
        add(&profile["file"])?;
    }
    let saved = project
        .sections
        .get("measurements")
        .cloned()
        .unwrap_or_else(|| Model::default().export());
    add(&saved["response"])?;
    for item in saved["rxmer"].as_array().into_iter().flatten() {
        add(item)?;
    }
    let model = Model::from_saved(&saved)?;
    Ok((
        inputs,
        (model.options.tolerance_seconds, model.response_tolerance),
    ))
}

/// Uses the downstream editor's existing playback limits before accepting a batch member.
pub(super) fn check_playback_budget(
    inputs: &[MeasurementInput],
    incoming: &MeasurementInput,
) -> Result<(), AdmissionIssue> {
    use crate::downstream::common::constants::MAX_MEASUREMENT_COLLECTION_ORIGINAL_BYTES;
    use merlin::downstream::MAX_SEQUENCE_VALUES;
    if incoming.kind != MeasurementKind::DownstreamRxmer {
        return Ok(());
    }
    let (bytes, values) = inputs
        .iter()
        .chain(std::iter::once(incoming))
        .filter(|m| m.kind == MeasurementKind::DownstreamRxmer)
        .fold((0usize, 0usize), |(bytes, values), m| {
            (
                bytes.saturating_add(m.delivery.bytes().len()),
                values.saturating_add(m.grid().map_or(0, |g| g.sample_count)),
            )
        });
    if bytes > MAX_MEASUREMENT_COLLECTION_ORIGINAL_BYTES || values > MAX_SEQUENCE_VALUES {
        return Err(AdmissionIssue::new("Resource limit","rxmer.collection","The accepted downstream playback collection would exceed its original-byte or carrier-value limit."));
    }
    Ok(())
}

/// Checks only physical coordinates that a downstream observation supplies.
pub(super) fn check_grid(
    settings: &TransmissionSettings,
    input: &MeasurementInput,
) -> Result<(), AdmissionIssue> {
    let Some(grid) = input.grid() else {
        return Ok(());
    };
    let spacing = settings.subcarrier_spacing.frequency_hz();
    if grid.spacing_hz != spacing {
        return Err(AdmissionIssue::mismatch(
            "subcarrier_spacing_hz",
            spacing,
            grid.spacing_hz,
        ));
    }
    let span = grid.sample_count as u64 * u64::from(grid.spacing_hz);
    if span > u64::from(settings.occupied_bandwidth_hz) {
        return Err(AdmissionIssue::mismatch(
            "occupied_bandwidth_hz",
            settings.occupied_bandwidth_hz,
            span,
        ));
    }
    Ok(())
}

pub(super) fn append(project: &mut Project, input: &MeasurementInput) -> Result<(), String> {
    let file = project_file::encode(input.delivery.name(), input.delivery.bytes());
    if input.kind == MeasurementKind::Profile {
        project.sections.insert(
            "profile".into(),
            json!({"file":file,"profile_id":input.profile}),
        );
    } else {
        let s = project
            .sections
            .entry("measurements".into())
            .or_insert_with(|| Model::default().export());
        if s.is_null() {
            *s = Model::default().export();
        }
        if input.kind == MeasurementKind::ChannelEstimate {
            s["response"] = file;
        } else {
            s["rxmer"]
                .as_array_mut()
                .ok_or("Invalid saved RxMER section")?
                .push(file);
        }
    }
    Ok(())
}
