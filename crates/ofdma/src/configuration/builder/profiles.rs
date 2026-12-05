/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Convert declared profiles to canonical Type-23 groups on the native slot map.
use super::{
    geometry::{bounds, interval_indices, Geometry},
    wire::{decode, Fields},
    BasicOfdmaError as Error, Result,
};
use crate::{
    api::ErrorCode,
    configuration::ucd::{self, Band, BurstDescriptor, ProfileGroup},
};
use serde::Serialize;
use serde_json::value::RawValue;
use std::ops::Range;

pub(super) const MAX_DATA_IUCS: usize = 7;
const REQUIRED_DATA_IUC: u8 = 13;
const MAX_PROFILE_GROUPS: usize = 126;
const PROFILE_FIELDS: &[&str] = &[
    "iuc",
    "default_modulation",
    "default_pilot_pattern",
    "frequency_overrides",
];
const OVERRIDE_FIELDS: &[&str] = &[
    "lower_frequency_hz",
    "upper_frequency_hz",
    "modulation",
    "pilot_pattern",
];
const MODULATIONS: &[&str] = &[
    "qpsk", "8qam", "16qam", "32qam", "64qam", "128qam", "256qam", "512qam", "1024qam", "2048qam",
    "4096qam",
];

/// Describes consecutive minislots with common modulation and pilot assignments.
#[derive(Debug, Serialize)]
pub(crate) struct Group {
    pub first_minislot: usize,
    pub count: usize,
    pub modulation_index: u8,
    pub pilot_pattern: crate::types::PilotPatternId,
    pub physical_spans: Vec<Band>,
}

/// Applies modulation and pilot assignments over a frequency interval in hertz.
#[derive(Debug, Serialize)]
pub(super) struct Override {
    pub lower_frequency_hz: merlin_dsp::types::rf::FrequencyHz,
    pub upper_frequency_hz: merlin_dsp::types::rf::FrequencyHz,
    pub modulation_index: u8,
    pub pilot_pattern: crate::types::PilotPatternId,
    pub source: String,
}

/// Groups the defaults, minislot groups and frequency overrides belonging to one IUC.
pub(super) struct Profile {
    pub iuc: crate::types::IntervalUsageCode,
    pub default: (u8, u8),
    pub groups: Vec<Group>,
    pub overrides: Vec<Override>,
}

fn pair(
    fields: &Fields<'_>,
    loading_key: &str,
    pilot_key: &str,
    geometry: &Geometry,
    family: &mut Option<bool>,
    iuc: crate::types::IntervalUsageCode,
) -> Result<(u8, u8)> {
    let value: String = fields.value(loading_key, "profile.modulation")?;
    let loading = if value == "zero" {
        0
    } else {
        // Table 29.21: index 1 is reserved; the first transmitting order is QPSK (index 2).
        MODULATIONS
            .iter()
            .position(|&name| name == value)
            .map(|index| index as u8 + 2)
            .ok_or_else(|| {
                Error::invalid("profile.modulation", fields.path(loading_key)).iuc(iuc)
            })?
    };
    let pilot = fields.value(pilot_key, "profile.pilot_pattern")?;
    if let Some(boosted) = geometry
        .mode
        .pilot_family(loading, pilot)
        .map_err(|_| Error::invalid("profile.pilot_pattern", fields.path(pilot_key)).iuc(iuc))?
    {
        if family.is_some_and(|old| old != boosted) {
            return Err(Error::invalid("profile.pilot_family", fields.path(pilot_key)).iuc(iuc));
        }
        *family = Some(boosted);
    }
    Ok((loading, pilot))
}

/// Compact equal logical neighbors while keeping each disjoint physical interval.
pub(super) fn group_slots(
    slots: impl IntoIterator<Item = (usize, u8, u8)>,
    width: usize,
) -> Vec<Group> {
    let mut groups = Vec::<Group>::new();
    for (index, (first, order, pattern)) in slots.into_iter().enumerate() {
        if groups
            .last()
            .is_none_or(|group| group.modulation_index != order || group.pilot_pattern != pattern)
        {
            groups.push(Group {
                first_minislot: index,
                count: 0,
                modulation_index: order,
                pilot_pattern: pattern,
                physical_spans: Vec::new(),
            });
        }
        // Each admitted physical bin is inside the native 4096-bin FFT.
        let group = groups.last_mut().expect("group exists for this slot");
        group.count += 1;
        let last = (first + width - 1) as u16;
        if let Some(previous) = group.physical_spans.last_mut() {
            if usize::from(previous.last) + 1 == first {
                previous.last = last;
                continue;
            }
        }
        group.physical_spans.push(Band {
            first: first as u16,
            last,
        });
    }
    groups
}

impl Profile {
    fn parse(
        raw: &RawValue,
        index: usize,
        geometry: &Geometry,
        family: &mut Option<bool>,
    ) -> Result<Self> {
        let path = format!("/iuc_profiles/{index}");
        let fields = Fields::read(raw, &path, PROFILE_FIELDS)?;
        let iuc = fields.value("iuc", "profile.iuc")?;
        if !ucd::data_iuc(iuc) {
            return Err(Error::new(
                ErrorCode::UnsupportedCapability,
                "profile.unsupported_iuc",
                fields.path("iuc"),
            )
            .iuc(iuc));
        }
        let default = pair(
            &fields,
            "default_modulation",
            "default_pilot_pattern",
            geometry,
            family,
            iuc,
        )?;
        let mut loading = vec![default; geometry.slots.len()];
        let mut intervals = Vec::<Range<usize>>::new();
        let mut overrides = Vec::new();
        for (position, raw) in fields
            .array::<MAX_PROFILE_GROUPS>("frequency_overrides")?
            .into_iter()
            .enumerate()
        {
            let source = format!("{path}/frequency_overrides/{position}");
            let fields = Fields::read(raw, &source, OVERRIDE_FIELDS)?;
            let hz = bounds(&fields)?;
            let indices = interval_indices(
                hz,
                geometry.mode.spacing_hz(),
                geometry.selected,
                geometry.origin,
                &source,
            )
            .map_err(|error| error.iuc(iuc))?;
            if intervals
                .iter()
                .any(|range| range.start < indices.end && indices.start < range.end)
            {
                return Err(Error::invalid("profile.override_overlap", source)
                    .interval(hz)
                    .iuc(iuc));
            }
            let value = pair(
                &fields,
                "modulation",
                "pilot_pattern",
                geometry,
                family,
                iuc,
            )?;
            let before = geometry.slots.partition_point(|&start| {
                start + geometry.mode.carriers_per_minislot() <= indices.start
            });
            let end = geometry.slots.partition_point(|&start| start < indices.end);
            if before == end {
                return Err(Error::invalid("profile.empty_override", source)
                    .interval(hz)
                    .iuc(iuc));
            }
            if geometry.slots[before] < indices.start {
                return Err(Error::invalid(
                    "profile.partial_minislot",
                    fields.path("lower_frequency_hz"),
                )
                .interval(hz)
                .iuc(iuc));
            }
            if geometry.slots[end - 1] + geometry.mode.carriers_per_minislot() > indices.end {
                return Err(Error::invalid(
                    "profile.partial_minislot",
                    fields.path("upper_frequency_hz"),
                )
                .interval(hz)
                .iuc(iuc));
            }
            loading[before..end].fill(value);
            intervals.push(indices);
            overrides.push(Override {
                lower_frequency_hz: hz[0],
                upper_frequency_hz: hz[1],
                modulation_index: value.0,
                pilot_pattern: value.1,
                source,
            });
        }
        let groups = group_slots(
            geometry
                .slots
                .iter()
                .copied()
                .zip(loading)
                .map(|(first, (order, pattern))| (first, order, pattern)),
            geometry.mode.carriers_per_minislot(),
        );
        if groups.len() > MAX_PROFILE_GROUPS {
            return Err(
                Error::new(ErrorCode::ResourceLimit, "profile.group_count", &path).iuc(iuc),
            );
        }
        Ok(Self {
            iuc,
            default,
            groups,
            overrides,
        })
    }

    pub(super) fn descriptor(&self) -> BurstDescriptor {
        BurstDescriptor {
            iuc: self.iuc,
            preamble_length_bits: None,
            preamble_offset_bits: None,
            initial_ranging_subcarriers: None,
            fine_ranging_subcarriers: None,
            ir_power_control: None,
            data_profile: Some(
                self.groups
                    .iter()
                    .map(|group| ProfileGroup {
                        modulation_index: group.modulation_index,
                        pilot_pattern: group.pilot_pattern,
                        additional_minislots: (group.count - 1) as u8,
                    })
                    .collect(),
            ),
        }
    }
}

pub(super) fn inventory(root: &Fields<'_>, geometry: &Geometry) -> Result<Vec<Profile>> {
    let mut profiles: Vec<Profile> = Vec::new();
    let mut family = None;
    for (index, raw) in
        super::wire::rows::<MAX_DATA_IUCS>(root.required("iuc_profiles")?, "/iuc_profiles")?
            .into_iter()
            .enumerate()
    {
        let profile = Profile::parse(raw, index, geometry, &mut family)?;
        if profiles.iter().any(|previous| previous.iuc == profile.iuc) {
            return Err(Error::invalid(
                "profile.duplicate_iuc",
                format!("/iuc_profiles/{index}/iuc"),
            )
            .iuc(profile.iuc));
        }
        profiles.push(profile);
    }
    if !profiles
        .iter()
        .any(|profile| profile.iuc == REQUIRED_DATA_IUC)
    {
        return Err(
            Error::invalid("profile.required_iuc13", "/iuc_profiles").iuc(REQUIRED_DATA_IUC)
        );
    }
    Ok(profiles)
}

pub(super) fn assignment(fields: &Fields<'_>, profiles: &[Profile]) -> Result<(u8, Vec<u8>)> {
    let pointer = fields.path("selected_iuc");
    let selected = fields.value("selected_iuc", "grant.selected_iuc")?;
    let advertised = |iuc| profiles.iter().any(|p| p.iuc == iuc);
    if !ucd::data_iuc(selected) {
        return Err(Error::new(
            ErrorCode::UnsupportedCapability,
            "grant.unsupported_iuc",
            pointer,
        )
        .iuc(selected));
    }
    if !advertised(selected) {
        return Err(Error::invalid("grant.unadvertised_iuc", pointer).iuc(selected));
    }
    if fields.member("assigned_iucs").is_none() {
        return Ok((selected, vec![selected]));
    }
    // MULPI 3.1 registered-CM assignment admits one or two advertised data IUCs.
    let mut assigned = Vec::new();
    for (index, raw) in fields.array::<2>("assigned_iucs")?.into_iter().enumerate() {
        let location = format!("/simulation/assigned_iucs/{index}");
        let iuc = decode(raw, &location, "assignment.iuc")?;
        if !ucd::data_iuc(iuc) {
            return Err(Error::new(
                ErrorCode::UnsupportedCapability,
                "assignment.unsupported_iuc",
                location,
            )
            .iuc(iuc));
        }
        if !advertised(iuc) {
            return Err(Error::invalid("assignment.unadvertised_iuc", location).iuc(iuc));
        }
        if assigned.contains(&iuc) {
            return Err(Error::invalid("assignment.duplicate_iuc", location).iuc(iuc));
        }
        assigned.push(iuc);
    }
    if !assigned.contains(&selected) {
        return Err(Error::invalid("grant.unassigned_iuc", pointer).iuc(selected));
    }
    Ok((selected, assigned))
}
