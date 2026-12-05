/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Pairwise spatial association and explicit upstream update lineage.
use super::*;
use sha2::{Digest, Sha256};
use MeasurementKind::*;

fn same<T: PartialEq + std::fmt::Debug>(
    field: &'static str,
    a: Option<&T>,
    b: Option<&T>,
) -> Result<(), AdmissionIssue> {
    if let (Some(a), Some(b)) = (a, b) {
        if a != b {
            return Err(AdmissionIssue::mismatch(field, a, b));
        }
    }
    Ok(())
}

fn same_mac(
    field: &'static str,
    accepted: Option<&MacAddress>,
    incoming: Option<&MacAddress>,
) -> Result<(), AdmissionIssue> {
    if let (Some(accepted), Some(incoming)) = (accepted, incoming) {
        if accepted != incoming {
            let display =
                |address: &MacAddress| address.map(|octet| format!("{octet:02X}")).join(":");
            let mut issue = AdmissionIssue::new(
                "Incompatible measurements",
                field,
                if field == "cm_mac" {
                    "The captures identify different cable modems."
                } else {
                    "The captures identify different CMTS devices."
                },
            );
            issue.accepted = Some(display(accepted));
            issue.incoming = Some(display(incoming));
            return Err(issue);
        }
    }
    Ok(())
}

/// Checks one staged input against every previously accepted member without mutation.
/// DS tolerances are the accepted RxMER/profile and channel-estimate time policies in seconds.
/// Raw upstream updates require an explicit measured plan authorizing their exact original.
pub fn associate(
    accepted: &[MeasurementInput],
    incoming: &MeasurementInput,
    rx_tolerance: u32,
    channel_tolerance: u32,
) -> Result<(), AdmissionIssue> {
    associate_with_plan(accepted, incoming, rx_tolerance, channel_tolerance, None)
}

/// Checks a drop against accepted deliveries and any measured plan from File → Open.
/// An admitted saved plan supplies its actual applied bank and explicit update lineage.
pub fn associate_with_plan(
    accepted: &[MeasurementInput],
    incoming: &MeasurementInput,
    rx_tolerance: u32,
    channel_tolerance: u32,
    configured_plan: Option<&MeasuredExperiment>,
) -> Result<(), AdmissionIssue> {
    if accepted.len() >= MAX_CAPTURES
        || accepted
            .iter()
            .try_fold(incoming.delivery.bytes().len(), |size, input| {
                size.checked_add(input.delivery.bytes().len())
            })
            .is_none_or(|n| n > MAX_TOTAL_ORIGINAL_BYTES)
    {
        return Err(AdmissionIssue::new(
            "Resource limit",
            "collection",
            "The measurement count or original-byte budget would be exceeded.",
        ));
    }
    if let Some(plan) = configured_plan {
        if let Some(candidate) = incoming.plan.as_ref() {
            if candidate.acquisition_document() != plan.acquisition_document() {
                return Err(AdmissionIssue::new(
                    "Incompatible measured configuration",
                    "measured.source_sha256",
                    "The supplied plan differs from the accepted executable project.",
                ));
            }
        } else {
            included(plan, incoming)?;
        }
    }
    for other in accepted {
        same(
            "direction",
            Some(&other.kind.direction()),
            Some(&incoming.kind.direction()),
        )?;
        if other.sha256 == incoming.sha256 {
            return Err(AdmissionIssue::new(
                "Duplicate capture",
                "sha256",
                format!(
                    "This original is already accepted as {}.",
                    other.delivery.name()
                ),
            ));
        }
        let a = &other.identity;
        let b = &incoming.identity;
        same_mac("cm_mac", a.cm.as_ref(), b.cm.as_ref())?;
        same("channel_id", a.channel.as_ref(), b.channel.as_ref())?;
        same_mac("cmts_mac", a.cmts.as_ref(), b.cmts.as_ref())?;
        same("ccap_interface", a.interface.as_ref(), b.interface.as_ref())?;
        let frequency = |identity: &Identity| {
            identity
                .ucd_origin_hz
                .or_else(|| identity.grid.as_ref().map(|g| g.zero_frequency_hz))
        };
        let spacing = |identity: &Identity| {
            identity
                .ucd_spacing_hz
                .or_else(|| identity.grid.as_ref().map(|g| g.spacing_hz))
        };
        same(
            "subcarrier_zero_hz",
            frequency(a).as_ref(),
            frequency(b).as_ref(),
        )?;
        same(
            "subcarrier_spacing_hz",
            spacing(a).as_ref(),
            spacing(b).as_ref(),
        )?;
        if let (Some(a), Some(b)) = (&a.grid, &b.grid) {
            if incoming.kind.direction() == ProjectDirection::Downstream
                || other.kind == incoming.kind
            {
                same(
                    "first_physical_carrier",
                    Some(&a.first_subcarrier_index),
                    Some(&b.first_subcarrier_index),
                )?;
                same(
                    "carrier_count",
                    Some(&a.sample_count),
                    Some(&b.sample_count),
                )?;
            }
        }
        if incoming.kind == other.kind
            && matches!(
                incoming.kind,
                Profile | ChannelEstimate | Ucd | MeasuredPlan
            )
        {
            return Err(AdmissionIssue::new(
                "Ambiguous capture",
                "measurement_type",
                "Use the direction editor to explicitly replace the existing source.",
            ));
        }
        if let (Some(a), Some(b)) = (other.epoch, incoming.epoch) {
            if other.kind == incoming.kind && a == b {
                return Err(AdmissionIssue::new(
                    "Ambiguous capture",
                    "capture_time",
                    "Different sources of the same kind claim the same epoch.",
                ));
            }
            if other.kind == AppliedBank && incoming.kind == AppliedBank && b < a {
                return Err(AdmissionIssue::mismatch("capture_time", a, b));
            }
            if other.kind != incoming.kind
                && incoming.kind.direction() == ProjectDirection::Downstream
            {
                let tolerance = if [other.kind, incoming.kind].contains(&ChannelEstimate) {
                    channel_tolerance
                } else {
                    rx_tolerance
                };
                if a.abs_diff(b) > tolerance {
                    return Err(AdmissionIssue::mismatch("capture_time", a, b));
                }
            }
        }
    }
    let initial = accepted.iter().find(|m| m.kind == AppliedBank);
    if let Some(plan) = &incoming.plan {
        if !plan.pre_eq_events.is_empty() {
            let bank = initial.ok_or_else(missing_bank)?;
            let expected = plan.pre_eq_initial.as_ref().ok_or_else(missing_bank)?;
            same(
                "pre_eq_initial.sha256",
                Some(&bank.sha256),
                Some(&digest(&expected.bytes)),
            )?;
        }
        for m in accepted {
            included(plan, m)?;
        }
    } else if let Some(plan) = accepted.iter().find_map(|m| m.plan.as_ref()) {
        included(plan, incoming)?;
    } else if configured_plan.is_none() && matches!(incoming.kind, LastUpdate | Ranging) {
        let bank = initial.ok_or_else(missing_bank)?;
        if let (Some(base), Some(next)) = (bank.epoch, incoming.epoch) {
            if next <= base {
                return Err(AdmissionIssue::mismatch("capture_time", base, next));
            }
        }
        return Err(AdmissionIssue::new("Missing update evidence","pre_eq.probe","Drop the measured plan with the matching base bank, probe, operation, application status and activation order, then retry this file."));
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn missing_bank() -> AdmissionIssue {
    AdmissionIssue::new(
        "Missing initial Pre-Eq",
        "pre_eq_initial",
        "Drop the compatible initial applied bank before retrying this update.",
    )
}
fn included(plan: &MeasuredExperiment, input: &MeasurementInput) -> Result<(), AdmissionIssue> {
    let found = match input.kind {
        Ucd => plan
            .ucd_fragments
            .iter()
            .any(|s| digest(&s.bytes) == input.sha256),
        UpstreamRxmer => plan.rxmer.iter().any(|s| digest(&s.bytes) == input.sha256),
        AppliedBank | LastUpdate | Ranging => {
            plan.pre_eq_initial
                .iter()
                .any(|s| digest(&s.bytes) == input.sha256)
                || plan
                    .pre_eq_events
                    .iter()
                    .any(|e| digest(&e.source.bytes) == input.sha256)
        }
        _ => false,
    };
    if found {
        Ok(())
    } else {
        Err(AdmissionIssue::new(
            "Missing association",
            "measured.source_sha256",
            "The admitted measured plan does not identify these exact original bytes.",
        ))
    }
}

/// Validates one observed file against the configured CM and frequency grid.
/// Raw inspection never supplies an ifIndex-to-UCID mapping or changes execution.
pub fn check_configuration(
    input: &MeasurementInput,
    config: &docsis_ofdma::api::ConfigurationDocument,
) -> Result<(), AdmissionIssue> {
    let preset = config
        .presets
        .iter()
        .find(|p| p.id == config.selected_preset)
        .ok_or_else(|| {
            AdmissionIssue::new(
                "Invalid configuration",
                "selected_preset",
                "Selected UCD context is missing.",
            )
        })?;
    let channel = &preset.channel;
    same_mac(
        "cm_mac",
        Some(&preset.assignment.cm_mac),
        input.identity.cm.as_ref(),
    )?;
    same(
        "channel_id",
        Some(&channel.upstream_channel_id),
        input.identity.channel.as_ref(),
    )?;
    if let Some(grid) = &input.identity.grid {
        same(
            "subcarrier_zero_hz",
            Some(&channel.subcarrier_zero_hz),
            Some(&grid.zero_frequency_hz),
        )?;
        let spacing = u32::from(channel.subcarrier_spacing_khz)
            * crate::common::constants::HERTZ_PER_KILOHERTZ;
        same(
            "subcarrier_spacing_hz",
            Some(&spacing),
            Some(&grid.spacing_hz),
        )?;
    }
    if input.kind == Ucd {
        let bytes = input.delivery.bytes();
        let ucd = crate::upstream::UcdCapture::from_mac_management(bytes)
            .or_else(|_| crate::upstream::UcdCapture::from_source_json(bytes))
            .map_err(super::classify::up_error)?;
        let projected = ucd
            .project_channel(channel.encompassed_bandwidth_hz)
            .map_err(super::classify::up_error)?;
        if &projected != channel {
            return Err(AdmissionIssue::new("Incompatible UCD","ucd.channel","The captured UCD differs from the selected channel's numerology, bands or burst descriptors."));
        }
    }
    Ok(())
}
