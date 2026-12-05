/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Inspect the current native configuration, including capture-projected UCD geometry.
use super::{
    inspection::{carrier_centers, BasicProfileInspection},
    profiles::group_slots,
};
use crate::{
    api::{ApiError, ApiResult, Simulation},
    configuration::{ConfigurationPreset, Profile, UsConfiguration},
    error::invalid,
};
use serde::Serialize;
use serde_json::{json, Value};

/// Frequency-plan classification independent of scheduling and pilot symbols.
#[derive(Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum EffectiveCarrierRole {
    Unused,
    Unallocated,
    Excluded,
    FixedGuard,
    Eligible,
}

/// Identifies a contiguous carrier range, its effective role and the assignment source.
#[derive(Serialize)]
pub(crate) struct EffectiveSpan {
    pub(crate) first: usize,
    pub(crate) last: usize,
    pub(crate) role: EffectiveCarrierRole,
    source: &'static str,
}

fn alignment_extents(
    axis: &[u64],
    spans: &[EffectiveSpan],
    spacing: u32,
) -> Option<([u64; 2], [u64; 2])> {
    let mut active = spans.iter().filter(|span| {
        matches!(
            span.role,
            EffectiveCarrierRole::Eligible | EffectiveCarrierRole::Unused
        )
    });
    let first = active.next()?;
    let last = active.next_back().unwrap_or(first);
    let centers = [axis[first.first], axis[last.last]];
    let half = u64::from(spacing) / 2;
    Some((centers, [centers[0].checked_sub(half)?, centers[1] + half]))
}

fn same_rf(candidate: &ConfigurationPreset, generated: &ConfigurationPreset) -> bool {
    let a = &candidate.channel;
    let b = &generated.channel;
    a.subcarrier_spacing_khz == b.subcarrier_spacing_khz
        && a.subcarrier_zero_hz == b.subcarrier_zero_hz
        && a.excluded_bands == b.excluded_bands
        && a.unused_bands == b.unused_bands
}

impl UsConfiguration {
    /// Resolve one advertised, unambiguous profile or return a structured admission error.
    pub(crate) fn profile_for_iuc(
        &self,
        iuc: crate::types::IntervalUsageCode,
    ) -> crate::PhyResult<&Profile> {
        let mut matches = self
            .profiles()
            .iter()
            .filter(|profile| profile.iuc() == iuc);
        let profile = matches
            .next()
            .ok_or_else(|| invalid("profile.unadvertised_iuc"))?;
        if matches.next().is_some() {
            return Err(invalid("profile.ambiguous_iuc"));
        }
        Ok(profile)
    }

    /// The physical mask is the effective post-association owner. Typed-only
    /// synthetic profiles have no UCD or RF association and can occupy edge bins.
    pub(crate) fn effective_spans(&self, profile: &Profile) -> Vec<EffectiveSpan> {
        let mode = self.waveform().numerology();
        let n = mode.fft_len();
        let from_ucd = self.ucd_origin_hz.is_some();
        let mut bins = vec![
            if from_ucd {
                (EffectiveCarrierRole::Unused, "effective_ucd.unused_bands")
            } else {
                (EffectiveCarrierRole::Unallocated, "typed.profile")
            };
            n
        ];
        for &index in self.excluded() {
            bins[index] = (
                EffectiveCarrierRole::Excluded,
                "unknown_exclusion_provenance",
            );
        }
        if from_ucd {
            let guard = mode.fixed_guard_bins();
            bins[..guard].fill((EffectiveCarrierRole::FixedGuard, "phy.fixed_fft_guard"));
            bins[n - guard..].fill((EffectiveCarrierRole::FixedGuard, "phy.fixed_fft_guard"));
        }
        for slot in profile.minislots() {
            bins[slot.first_carrier..slot.first_carrier + mode.carriers_per_minislot()]
                .fill((EffectiveCarrierRole::Eligible, "effective.profile"));
        }
        let mut spans = vec![];
        let mut first = 0;
        while first < n {
            let (role, source) = bins[first];
            let end = first
                + bins[first..]
                    .iter()
                    .take_while(|&&marker| marker == (role, source))
                    .count();
            spans.push(EffectiveSpan {
                first,
                last: end - 1,
                role,
                source,
            });
            first = end;
        }
        spans
    }

    /// Return authoritative carrier centers when the effective configuration supplies UCD tuning.
    /// # Returns
    /// Physical RF centers in Hz for each FFT bin, or None without an admitted origin.
    pub fn rf_centers(&self) -> Option<Vec<u64>> {
        self.ucd_origin_hz
            .map(|origin| carrier_centers(origin, self.waveform().numerology()))
    }
}

impl Profile {
    /// Partition this profile using the same effective groups reported by the IUC inspector.
    pub(crate) fn loading_groups(&self, width: usize) -> Vec<super::profiles::Group> {
        group_slots(
            self.minislots()
                .iter()
                .map(|slot| (slot.first_carrier, slot.loading, slot.pilot_pattern)),
            width,
        )
    }
}

impl Simulation {
    /// Inspects one advertised IUC against the current effective physical configuration.
    ///
    /// # Arguments
    /// * `iuc` - The passive profile lookup. The grant's selected IUC stays unchanged.
    /// # Returns
    /// Bounded geometry, loading groups, independent selected/inspected identities,
    /// and RF carrier centers where supplied by the effective UCD. Unavailable
    /// Basic provenance, assignment or RF alignment is represented explicitly.
    /// # Errors
    /// Missing configuration, absent or ambiguous IUCs and export limits reject
    /// without selecting a profile, running a simulation or advancing source state.
    pub fn inspect_profile(
        &self,
        iuc: crate::types::IntervalUsageCode,
    ) -> ApiResult<BasicProfileInspection> {
        let us = &self
            .configuration()
            .ok_or(ApiError::MissingSetting)?
            .us_configuration;
        let profile = us.profile_for_iuc(iuc)?;
        let mode = us.waveform().numerology();
        let width = mode.carriers_per_minislot();
        let spans = us.effective_spans(profile);
        let groups = profile.loading_groups(width);
        let axis = us.rf_centers();
        let extents = axis
            .as_deref()
            .and_then(|axis| alignment_extents(axis, &spans, mode.spacing_hz()));
        let canonical = self
            .document()
            .and_then(|doc| doc.presets.iter().find(|p| p.id == doc.selected_preset));
        let advertised: Vec<_> = us.profiles().iter().map(Profile::iuc).collect();
        let mut record = json!({
            "iuc":iuc,
            "selected_iuc":us.selected_profile().iuc(),
            "assigned_iucs":canonical.map(|p|&p.assignment.assigned_iucs),
            "advertised_iucs":advertised,
            "spacing_hz":mode.spacing_hz(),
            "fft_bins":mode.fft_len(),
            "carriers_per_minislot":width,
            "eligible_minislots":profile.minislots().len(),
            "origin_hz":us.ucd_origin_hz,
            "origin_source":if axis.is_some(){"effective_ucd.subcarrier_zero_hz"}else{"unknown"},
            "carrier_centers_hz":axis,
            "active_centers_hz":extents.map(|v|v.0),
            "physical_edges_hz":extents.map(|v|v.1),
            "spans":spans,
            "groups":groups,
            "options":self.options(),
            "receiver_observations":self.receiver_observation_policy(),
            "source_kind":if us.ucd_origin_hz.is_some(){"effective_ucd"}else{"typed"},
            "template":null,
            "requested_centers_hz":null,
            "default_modulation_index":null,
            "default_pilot_pattern":null,
            "overrides":null,
            "profile_source":"effective.profile",
            "field_origins":null,
            "output":null
        });
        if let (Some(source), Some(current)) = (self.basic_source(), canonical) {
            let generated = &source.document().presets[0];
            if let Ok(view) = source.inspect_profile(iuc) {
                let original: Value = serde_json::from_str(view.as_json())?;
                record["output"] = original["output"].clone();
                if same_rf(current, generated) {
                    for key in ["origin_source", "requested_centers_hz", "spans"] {
                        record[key] = original[key].clone();
                    }
                    if record["groups"] == original["groups"] {
                        for key in [
                            "default_modulation_index",
                            "default_pilot_pattern",
                            "overrides",
                            "profile_source",
                        ] {
                            record[key] = original[key].clone();
                        }
                    }
                }
                if self
                    .document()
                    .is_some_and(|doc| doc.same_contents(source.document()))
                {
                    record["source_kind"] = json!("basic");
                    record["template"] = json!(source.template());
                    record["field_origins"] = original["field_origins"].clone();
                }
            }
        }
        BasicProfileInspection::from_record(iuc, &record)
    }
}
