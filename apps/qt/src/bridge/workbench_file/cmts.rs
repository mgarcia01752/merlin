/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Detached downstream wizard requests; accepted state changes only on guarded Apply.
use super::{bridge, drop_downstream, WorkbenchFileRust};
use crate::{
    downstream::workbench::{
        project_file::{self, Project},
        project_load::{PreparedProject, SaveOptions},
        session,
    },
    shell::Direction,
};
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use merlin::{
    common::{
        admission::{associate, MeasurementInput, MeasurementKind},
        ProjectDirection,
    },
    downstream::{
        inputs::profile_export, CmtsDesign, DesignedChannel, NamedCapture, TransmissionSettings,
    },
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::pin::Pin;

/// Detached engineer choices and individually selected original hashes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    design: CmtsDesign,
    settings: TransmissionSettings,
    remove: Vec<String>,
    confirmed: bool,
}

/// Selection of original captures, checked independently of the editable RF and profile pages.
#[derive(Deserialize)]
struct InputSelection {
    remove: Vec<String>,
}

/// Reads only the fields owned by this page and its prerequisites when checking an unfinished draft.
fn read_draft(action: &str, request: &str) -> Result<Draft, String> {
    let mut packet: Value = serde_json::from_str(request).map_err(|e| e.to_string())?;
    if !packet.is_object() || !packet["design"].is_object() || !packet["settings"].is_object() {
        return Err("The wizard request must contain a design and transmission settings.".into());
    }
    if matches!(
        action,
        "channel" | "coordinates" | "plc" | "timing" | "bands" | "nearest_plc" | "echo_budget"
    ) {
        let mut design = serde_json::to_value(CmtsDesign::default()).map_err(|e| e.to_string())?;
        let raw = &packet["design"];
        for field in ["zero_hz", "channel_id", "mac_address", "coverage"] {
            design[field] = raw[field].clone();
        }
        if action != "channel" {
            for field in ["plc_hz", "plc_reference"] {
                design[field] = raw[field].clone();
            }
        }
        if matches!(action, "bands" | "nearest_plc") {
            for field in ["exclusions", "excluded_centers_hz", "pilot_density"] {
                design[field] = raw[field].clone();
            }
        }
        packet["design"] = design;
        if matches!(action, "coordinates" | "channel" | "plc" | "nearest_plc") {
            let mut settings =
                serde_json::to_value(TransmissionSettings::default()).map_err(|e| e.to_string())?;
            for field in ["occupied_bandwidth_hz", "subcarrier_spacing"] {
                settings[field] = packet["settings"][field].clone();
            }
            packet["settings"] = settings;
        }
    }
    if packet["design"]["mac_address"].is_null() {
        return Err(
            "Enter the CM MAC address as six hexadecimal octets, for example 02:00:00:00:00:01."
                .into(),
        );
    }
    if !packet["design"]["channel_id"]
        .as_u64()
        .is_some_and(|id| u8::try_from(id).is_ok())
    {
        return Err("Channel identifier must be a whole number from 0 to 255.".into());
    }
    serde_json::from_value(packet).map_err(|e| {
        format!("Check the entered setting. Frequencies must resolve to whole Hz. {e}")
    })
}

fn packet(project: &Project) -> Result<Value, String> {
    let (inputs, (rx_tolerance, response_tolerance)) = drop_downstream::inventory(project)?;
    let profile = project.sections.get("profile");
    let saved = profile.and_then(|v| v.get("cmts_design"));
    let mut design = match saved {
        Some(v) => serde_json::from_value(v.clone()).map_err(|e| e.to_string())?,
        None => CmtsDesign::synthetic_draft(),
    };
    if saved.is_none() {
        use merlin::downstream::{CmtsSetting::*, SettingOrigin};
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "The workstation clock precedes the PNM timestamp range.")?;
        design.epoch = now
            .as_secs()
            .try_into()
            .map_err(|_| "The workstation time exceeds the PNM timestamp range.")?;
        design.origins.insert(Epoch, SettingOrigin::Derived);
        let defaults = TransmissionSettings::default();
        for (field, differs) in [
            (
                OccupiedBandwidthHz,
                project.transmission.occupied_bandwidth_hz != defaults.occupied_bandwidth_hz,
            ),
            (
                SubcarrierSpacing,
                project.transmission.subcarrier_spacing != defaults.subcarrier_spacing,
            ),
            (
                CyclicPrefixSamples,
                project.transmission.cyclic_prefix_samples != defaults.cyclic_prefix_samples,
            ),
            (
                RollOffSamples,
                project.transmission.roll_off_samples != defaults.roll_off_samples,
            ),
            (
                TimeInterleaverDepth,
                project.transmission.time_interleaver_depth != defaults.time_interleaver_depth,
            ),
        ] {
            if differs {
                design.origins.insert(field, SettingOrigin::Explicit);
            }
        }
    }
    let rows: Vec<_> = inputs
        .iter()
        .map(|input| {
            let identity = input.downstream_identity();
            json!({
                "name": input.delivery.name(),
                "kind": input.kind,
                "sha256": input.sha256,
                "epoch": input.epoch,
                "channel": identity.map(|id| id.1),
                "mac": identity.map(|id| id.0),
                "grid": input.grid(),
                "manual": input.kind == MeasurementKind::Profile && saved.is_some()
            })
        })
        .collect();
    Ok(json!({
        "design": design,
        "settings": project.transmission,
        "inputs": rows,
        "editing": saved.is_some(),
        "profile": profile.and_then(|value| value.get("profile_id")),
        "rx_tolerance": rx_tolerance,
        "response_tolerance": response_tolerance,
        "playback": project.sections.get("measurements").and_then(|value| value.get("options")),
        "choices": CmtsDesign::choices(project.transmission.subcarrier_spacing)
    }))
}

fn preview(channel: &DesignedChannel) -> Value {
    let grid = channel.dpd.grid();
    let mut start = 0;
    let mut role_counts = std::collections::BTreeMap::new();
    let mut spans = Vec::new();
    for group in channel
        .dpd
        .carriers()
        .chunk_by(|a, b| a.carrier_type == b.carrier_type && a.bit_loading == b.bit_loading)
    {
        let role = group[0].carrier_type;
        *role_counts.entry(role).or_insert(0usize) += group.len();
        spans.push(
            json!({"start":start,"count":group.len(),"role":role,"bits":group[0].bit_loading}),
        );
        start += group.len();
    }
    let data_bins = role_counts
        .get(&merlin::downstream::ProfileCarrierRole::Data)
        .copied()
        .unwrap_or_default();
    let layout = channel.ocd.configuration().layout();
    json!({"grid":grid,"first_hz":channel.plc_first_hz,"center_hz":channel.plc_center_hz,"plc_bin":layout.plc_first_bin,
        "lower_hz":grid.frequency(0).ok(),"upper_hz":grid.frequency(grid.sample_count-1).ok(),
        "role_counts":role_counts,"data_hz":data_bins as u64*u64::from(grid.spacing_hz),"excluded":layout.excluded_bins.len(),
        "protected_hz":channel.protected_hz,"additional_pilots":layout.additional_continuous_pilots.len(),"spans":spans})
}
fn retained_inputs(
    project: &Project,
    removals: &[String],
    inputs: Vec<MeasurementInput>,
) -> Result<Vec<MeasurementInput>, String> {
    let mut retained = Vec::new();
    let manual = project
        .sections
        .get("profile")
        .and_then(|p| p.get("cmts_design"))
        .is_some();
    if removals
        .iter()
        .any(|id| !inputs.iter().any(|m| m.sha256 == *id))
    {
        return Err("The selected measurement changed. Reopen the wizard.".into());
    }
    for input in inputs {
        if removals.contains(&input.sha256) {
            continue;
        }
        if input.kind == MeasurementKind::Profile {
            if manual {
                continue;
            }
            return Err(format!(
                "Stage removal of captured DPD {} before replacing it with a manual profile.",
                input.delivery.name()
            ));
        }
        retained.push(input);
    }
    Ok(retained)
}

fn prepare(project: &mut Project, draft: &Draft, channel: &DesignedChannel) -> Result<(), String> {
    let (inputs, (rx_tolerance, response_tolerance)) = drop_downstream::inventory(project)?;
    let retained = retained_inputs(project, &draft.remove, inputs)?;
    let bytes = if draft.design.other_profiles.is_empty() {
        profile_export::encode(&channel.dpd, draft.design.epoch)
    } else {
        let profiles = draft
            .design
            .build_profiles(&draft.settings)
            .map_err(|e| e.message().to_owned())?;
        profile_export::encode_profiles(&profiles, draft.design.epoch)
    }
    .map_err(|e| e.message().to_owned())?;
    let original = NamedCapture::new(profile_export::SYNTHETIC_PROFILE_NAME, bytes)
        .map_err(|e| e.to_string())?;
    let generated = MeasurementInput::decode(original, ProjectDirection::Downstream)
        .map_err(|(_, e)| e.explanation)?;
    associate(&retained, &generated, rx_tolerance, response_tolerance).map_err(|e| {
        format!(
            "{}: {} (retained {}, proposed {}). Revise the channel or stage removal.",
            e.field,
            e.explanation,
            e.accepted.as_deref().unwrap_or("—"),
            e.incoming.as_deref().unwrap_or("—")
        )
    })?;
    if let Some(measurements) = project.sections.get_mut("measurements") {
        let removed = |file: &Value| {
            file["sha256"]
                .as_str()
                .is_some_and(|s| draft.remove.iter().any(|id| id == s))
        };
        if removed(&measurements["response"]) {
            measurements["response"] = Value::Null;
        }
        if let Some(items) = measurements["rxmer"].as_array_mut() {
            items.retain(|file| !removed(file));
        }
        if let Some(selected) = measurements
            .get_mut("options")
            .and_then(|options| options.get_mut("selected_captures"))
            .and_then(Value::as_array_mut)
        {
            selected.retain(|v| {
                !draft
                    .remove
                    .iter()
                    .any(|id| Some(id.as_str()) == v.as_str())
            });
            if selected.is_empty() {
                if measurements["rxmer"]
                    .as_array()
                    .is_some_and(|v| !v.is_empty())
                {
                    return Err("Removing every selected RxMER would change the playback policy. Select a retained capture in the RxMER editor first.".into());
                }
                measurements["options"]["selected_captures"] = Value::Null;
            }
        }
    }
    project.transmission = draft.settings.clone();
    project.sections.insert("profile".into(),json!({"file":project_file::encode(generated.delivery.name(),generated.delivery.bytes()),"profile_id":draft.design.profile_id,"cmts_design":draft.design}));
    Ok(())
}

impl WorkbenchFileRust {
    fn cmts(&mut self, action: &str, options: &str, request: &str) -> Result<Value, String> {
        use crate::downstream::common::constants::MAX_SAVE_OPTIONS_PACKET_BYTES;
        let app = self.context.application.clone();
        let direction = Direction::Downstream;
        if app.active().is_some()
            || app.selected_direction() != direction
            || self.loader.is_loading()
            || self.dropping.is_some()
            || self.intent.is_some()
            || self.recovery.is_some()
        {
            return Err("Finish the active operation before configuring the CMTS.".into());
        }
        if options.len() > MAX_SAVE_OPTIONS_PACKET_BYTES
            || request.len() > merlin::downstream::MAX_CMTS_DESIGN_BYTES
        {
            return Err("Wizard request exceeds the editor limit.".into());
        }
        let guard = app.snapshot(direction);
        if action == "open" {
            let (project, _) = drop_downstream::project(
                options.as_bytes(),
                session::saved_sections(&self.context),
            )?;
            let data = packet(&project)?;
            self.cmts_guard = Some(guard);
            return Ok(data);
        }
        if self.cmts_guard != Some(guard) {
            return Err("The accepted Workbench changed. Reopen the wizard.".into());
        }
        if action == "inputs" {
            let (project, _) = drop_downstream::project(
                options.as_bytes(),
                session::saved_sections(&self.context),
            )?;
            let (inputs, _) = drop_downstream::inventory(&project)?;
            let selection: InputSelection =
                serde_json::from_str(request).map_err(|e| e.to_string())?;
            retained_inputs(&project, &selection.remove, inputs)?;
            return Ok(json!({}));
        }
        let draft = read_draft(action, request)?;
        if action == "channel" {
            draft
                .design
                .check_channel_plan(&draft.settings)
                .map_err(|e| e.message().to_owned())?;
            return Ok(json!({}));
        }
        if matches!(action, "profiles" | "review" | "apply" | "export") {
            draft
                .design
                .check_transmitter(&draft.settings)
                .map_err(|e| e.message().to_owned())?;
            if action == "profiles" {
                return Ok(json!({}));
            }
        }
        if action == "nearest_plc" {
            let nearest = draft
                .design
                .nearest_plc(&draft.settings)
                .map_err(|error| error.message().to_owned())?;
            return Ok(json!({"nearest_hz": nearest}));
        }
        if action == "profile_bandwidth" {
            let channel = draft
                .design
                .build(&draft.settings)
                .map_err(|error| error.message().to_owned())?;
            let bandwidth = channel
                .profile_bandwidth()
                .map_err(|error| error.message().to_owned())?;
            return serde_json::to_value(bandwidth).map_err(|error| error.to_string());
        }
        if action == "echo_budget" {
            let configuration = merlin::downstream::TransmissionConfiguration::new(draft.settings)
                .map_err(|error| error.message().to_owned())?;
            return crate::downstream::instruments::spectrum::symbol_timing::report(
                &configuration,
                None,
                "CMTS configuration draft",
            );
        }
        if action == "coordinates" {
            let grid = draft
                .design
                .grid(&draft.settings)
                .map_err(|e| e.to_string())?;
            let (first, center) = draft
                .design
                .plc_frequencies(&draft.settings)
                .map_err(|e| e.to_string())?;
            let lower = grid.frequency(0).map_err(|e| e.to_string())?;
            let upper = grid
                .frequency(grid.sample_count - 1)
                .map_err(|e| e.to_string())?;
            let half_bin = u64::from(grid.spacing_hz / 2);
            return Ok(json!({
                "lower_hz": lower, "upper_hz": upper, "grid": grid,
                "band_edges_hz": [u64::from(lower)-half_bin, u64::from(upper)+half_bin],
                "first_hz": first, "center_hz": center,
                "fft": draft.settings.subcarrier_spacing.fft_samples(),
                "choices": CmtsDesign::choices(draft.settings.subcarrier_spacing)
            }));
        }
        let channel = draft.design.build(&draft.settings).map_err(|error| {
            if action == "plc" {
                if let Some(frequency) = draft.design.plc_hz {
                    let reference = match draft.design.plc_reference {
                        merlin::downstream::PlcReference::FirstCarrier => "First PLC carrier center",
                        merlin::downstream::PlcReference::GroupCenter => "PLC group center",
                    };
                    let mhz = f64::from(frequency) / f64::from(merlin::downstream::HZ_PER_MHZ);
                    return format!("{reference}: {mhz} MHz. {} Choose a frequency that places the entire protected neighborhood on the channel.", error.message());
                }
            }
            error.message().to_owned()
        })?;
        if matches!(action, "plc" | "timing" | "bands" | "layout") {
            return Ok(preview(&channel));
        }
        let (mut project, opts): (Project, SaveOptions) =
            drop_downstream::project(options.as_bytes(), session::saved_sections(&self.context))?;
        prepare(&mut project, &draft, &channel)?;
        // The previous run's readiness is not a prerequisite for an explicitly
        // incomplete edit. The prepared native receiver recomputes eligibility.
        let mut opts = opts;
        if project
            .sections
            .get("measurements")
            .and_then(|value| value.get("rxmer"))
            .and_then(Value::as_array)
            .is_none_or(Vec::is_empty)
        {
            opts.runnable = false;
        }
        let candidate = PreparedProject::for_drop(
            project,
            &opts,
            &app,
            guard,
            session::snapshot(&self.context),
        )?;
        if action == "export" {
            let Some(uri) = crate::platform::native_file_picker::cmts_profile()? else {
                return Ok(json!({"cancelled":true}));
            };
            let path = super::path(&uri)?;
            let profiles = draft
                .design
                .build_profiles(&draft.settings)
                .map_err(|e| e.message().to_owned())?;
            profile_export::save_profiles(&path, &profiles, draft.design.epoch)
                .map_err(|e| e.to_string())?;
            return Ok(json!({"exported":true}));
        }
        match action {
            "review" => Ok(preview(&channel)),
            "apply" => {
                if !draft.remove.is_empty() && !draft.confirmed {
                    return Err("Confirm each staged removal on the Review page.".into());
                }
                let adopted = candidate.adopt_transaction(&self.context, |ready| {
                    app.configure_downstream_if(guard.key, ready)
                        .map_err(|e| format!("{e:?}"))
                })?;
                self.cmts_guard = None;
                Ok(json!({"downstream":adopted.metadata.value()}))
            }
            _ => Err("Unknown wizard operation.".into()),
        }
    }
}
impl bridge::WorkbenchFile {
    /// Dispatches a bounded manual CMTS editor request to the downstream file owner.
    pub fn cmts_wizard(
        mut self: Pin<&mut Self>,
        action: &QString,
        options: &QString,
        draft: &QString,
    ) -> QString {
        let value = self
            .as_mut()
            .rust_mut()
            .cmts(
                &action.to_string(),
                &options.to_string(),
                &draft.to_string(),
            )
            .unwrap_or_else(|e| json!({"error":e}));
        QString::from(&value.to_string())
    }
}

#[cfg(test)]
#[path = "cmts_tests.rs"]
mod tests;
