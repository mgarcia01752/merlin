/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Compact passive views retain source identities alongside the canonical result.
use super::{
    geometry::Geometry,
    geometry::Span,
    profiles::{Group, Override, Profile},
    template::{Inputs, Outputs, TEMPLATE},
    BasicOfdmaError as Error, Result,
};
use crate::{
    api::{ApiResult, ExperimentOptions, ReceiverObservationPolicy},
    common::constants::MAX_CONFIGURATION_DOCUMENT_BYTES,
    configuration::ConfigurationDocument,
};
use merlin_api::{retention_support::RetainedPayload, RetainedFootprint};
use serde::Serialize;
use std::{collections::BTreeMap, sync::Arc};

/// Frozen passive inspection of one explicitly advertised IUC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasicProfileInspection {
    pub(super) iuc: crate::types::IntervalUsageCode,
    json: Arc<str>,
}
impl BasicProfileInspection {
    pub(super) fn from_record(
        iuc: crate::types::IntervalUsageCode,
        record: &impl Serialize,
    ) -> ApiResult<Self> {
        let json = crate::api::bounded_json(record, MAX_CONFIGURATION_DOCUMENT_BYTES)?;
        Ok(Self {
            iuc,
            json: Arc::from(json),
        })
    }

    pub(super) fn as_json(&self) -> &str {
        &self.json
    }

    /// Exports the immutable backend-owned inspection as bounded UTF-8 JSON.
    ///
    /// # Returns
    /// A separate compact string. Querying never schedules or consumes a grant.
    pub fn to_json(&self) -> ApiResult<String> {
        Ok(self.json.to_string())
    }
}
impl RetainedPayload for BasicProfileInspection {
    fn retained_children(&self) -> Option<RetainedFootprint> {
        self.json.retained_children()
    }
}

fn origins(
    input: &Inputs<'_>,
    g: &Geometry,
    doc: &ConfigurationDocument,
) -> BTreeMap<String, String> {
    let mut result = BTreeMap::new();
    // Longest matching JSON Pointer owns a canonical field and all of its descendants.
    // Constant synthetic identities, nulls, channel headers and budgets follow the field ledger.
    result.insert(String::new(), TEMPLATE.to_owned());
    let mut assign = |target: &str, source: &str| {
        result.insert(target.into(), source.into());
    };
    let ucd = "/presets/0/channel";
    for (target, key) in [
        ("cyclic_prefix_samples", "cyclic_prefix_samples"),
        ("rolloff_samples", "rolloff_samples"),
        ("frame_symbols", "symbols_per_frame"),
        ("subcarrier_spacing_khz", "subcarrier_spacing_khz"),
    ] {
        if input.channel.member(key).is_some() {
            assign(&format!("{ucd}/{target}"), &input.channel.path(key));
        }
    }
    assign(&format!("{ucd}/subcarrier_zero_hz"), g.origin_source);
    assign(
        &format!("{ucd}/excluded_bands"),
        "derived.fixed_guard_out_of_span_and_user_exclusions",
    );
    assign(&format!("{ucd}/unused_bands"), "derived.user_unused_runs");
    assign(
        &format!("{ucd}/encompassed_bandwidth_hz"),
        "derived.nonexcluded_outer_edges",
    );
    for profile in 0..doc.presets[0].channel.bursts.len() {
        assign(
            &format!("{ucd}/bursts/{profile}/iuc"),
            &format!("/iuc_profiles/{profile}/iuc"),
        );
        assign(
            &format!("{ucd}/bursts/{profile}/data_profile"),
            "derived.ordered_minislot_loading_and_pilots",
        );
    }
    assign(
        "/presets/0/assignment/assigned_iucs",
        if input.simulation.member("assigned_iucs").is_some() {
            "/simulation/assigned_iucs"
        } else {
            "derived.singleton_selected_iuc"
        },
    );
    for key in ["selected_iuc", "frames", "grants"] {
        if input.simulation.member(key).is_some() {
            assign(&input.simulation.path(key), &input.simulation.path(key));
        }
    }
    if input.simulation.member("source").is_some() {
        assign("/simulation/source_seed", "/simulation/source/seed");
    }
    for (target, key) in [
        ("estimator", "channel_estimation"),
        ("maximum_pilot_gap", "maximum_pilot_gap"),
        ("ldpc_iterations", "ldpc_max_iterations"),
    ] {
        if input.receiver.member(key).is_some() {
            assign(&format!("/simulation/{target}"), &input.receiver.path(key));
        }
    }
    for (target, key, kind, synthetic) in [
        (
            "channel",
            "channel_model",
            "type",
            doc.simulation.channel.is_some(),
        ),
        (
            "synthetic_pre_eq",
            "pre_equalization",
            "mode",
            doc.simulation.synthetic_pre_eq.is_some(),
        ),
    ] {
        if input.root.member(key).is_some() {
            let source = if synthetic { "parameters" } else { kind };
            assign(
                &format!("/simulation/{target}"),
                &format!("/{key}/{source}"),
            );
        }
    }
    assign("/simulation/minislots", "derived.all_eligible_minislots");
    assign(
        "/simulation/retained_taps",
        "derived.requested_spectrum_and_qam_taps",
    );
    assign(
        "/simulation/retained_points",
        "derived.fft_size_times_selected_taps",
    );
    for key in super::template::OUTPUT_FIELDS {
        let origin = if input.output.member(key).is_some() {
            input.output.path(key)
        } else {
            TEMPLATE.into()
        };
        assign(&format!("/output/{key}"), &origin);
    }
    result
}

/// Exposes a Basic profile's selected IUC, physical allocation and modulation assignments.
#[derive(Serialize)]
struct Inspection<'a> {
    template: &'static str,
    source_kind: &'static str,
    iuc: crate::types::IntervalUsageCode,
    selected_iuc: crate::types::IntervalUsageCode,
    assigned_iucs: &'a [u8],
    advertised_iucs: &'a [u8],
    spacing_hz: merlin_dsp::types::rf::CarrierSpacingHz,
    fft_bins: usize,
    carriers_per_minislot: usize,
    origin_hz: u32,
    carrier_centers_hz: &'a [u64],
    origin_source: &'a str,
    active_centers_hz: [u32; 2],
    physical_edges_hz: [u32; 2],
    requested_centers_hz: [u32; 2],
    eligible_minislots: usize,
    spans: &'a [Span],
    groups: &'a [Group],
    overrides: &'a [Override],
    default_modulation_index: u8,
    default_pilot_pattern: u8,
    profile_source: String,
    field_origins: &'a BTreeMap<String, String>,
    options: &'a ExperimentOptions,
    receiver_observations: ReceiverObservationPolicy,
    output: &'a Outputs,
}

pub(super) fn inspections(
    input: &Inputs<'_>,
    g: &Geometry,
    profiles: &[Profile],
    doc: &ConfigurationDocument,
    options: &ExperimentOptions,
    policy: ReceiverObservationPolicy,
    outputs: &Outputs,
) -> Result<Vec<BasicProfileInspection>> {
    let axis = carrier_centers(g.origin, g.mode);
    let advertised: Vec<_> = profiles.iter().map(|p| p.iuc).collect();
    let field_origins = origins(input, g, doc);
    profiles
        .iter()
        .enumerate()
        .map(|(index, profile)| {
            let record = Inspection {
                template: TEMPLATE,
                source_kind: "basic",
                iuc: profile.iuc,
                selected_iuc: doc.simulation.selected_iuc,
                assigned_iucs: &doc.presets[0].assignment.assigned_iucs,
                advertised_iucs: &advertised,
                spacing_hz: g.mode.spacing_hz(),
                fft_bins: g.mode.fft_len(),
                carriers_per_minislot: g.mode.carriers_per_minislot(),
                origin_hz: g.origin,
                carrier_centers_hz: &axis,
                origin_source: g.origin_source,
                active_centers_hz: g.active_centers,
                physical_edges_hz: g.edges,
                requested_centers_hz: g.selected,
                eligible_minislots: g.slots.len(),
                spans: &g.spans,
                groups: &profile.groups,
                overrides: &profile.overrides,
                default_modulation_index: profile.default.0,
                default_pilot_pattern: profile.default.1,
                profile_source: format!("/iuc_profiles/{index}"),
                field_origins: &field_origins,
                options,
                receiver_observations: policy,
                output: outputs,
            };
            BasicProfileInspection::from_record(profile.iuc, &record)
                .map_err(|err| Error::native("/iuc_profiles", err))
        })
        .collect()
}

/// RF centers use widened arithmetic even at the top of the u32 UCD origin range.
pub(super) fn carrier_centers(origin: u32, mode: crate::configuration::Numerology) -> Vec<u64> {
    let spacing = u64::from(mode.spacing_hz());
    (0..mode.fft_len())
        .map(|bin| u64::from(origin) + bin as u64 * spacing)
        .collect()
}
