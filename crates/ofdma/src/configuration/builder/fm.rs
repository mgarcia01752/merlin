// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Plan a US FM exclusion without changing a Basic draft or its carrier grid.
use super::{
    geometry::{Geometry, Role, CHANNEL_FIELDS},
    BasicOfdmaConfiguration, BasicOfdmaError as Error, Fields, Result,
};
use crate::configuration::Numerology;
use merlin_dsp::types::rf::FrequencyHz;
use serde::Serialize;
use std::ops::Range;

/// US FM broadcast allocation from 47 CFR §73.201, before any user guard.
const FM_HZ: [FrequencyHz; 2] = [88_000_000, 108_000_000];

/// Geometry-only preview of a single additional Basic exclusion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FmExclusionPlan {
    /// Requested physical edges including both guards, before clipping.
    pub requested_hz: [FrequencyHz; 2],
    /// First excluded and exclusive upper carrier centers for the Basic row.
    pub centers_hz: [FrequencyHz; 2],
    /// Actual physical edges of the removed bins after clipping and alignment.
    pub edges_hz: [FrequencyHz; 2],
    /// Number of carriers removed by this exclusion alone.
    pub excluded_carriers: usize,
    /// Eligible whole minislots after all exclusions and unused bands.
    pub remaining_minislots: usize,
}

impl BasicOfdmaConfiguration {
    /// Plans an optional exclusion for the guarded 88–108 MHz US FM band.
    ///
    /// # Arguments
    /// * `channel_json` - Basic v1 channel object alone, without a prior generated row.
    /// * `guard_hz` - Extra physical protection on each edge in whole Hz.
    /// # Returns
    /// None for disjoint physical spans. Append the returned center bounds to
    /// excluded_bands and admit the complete recipe before applying the change.
    /// # Errors
    /// Rejects invalid geometry, overlapping rows and exhausted channels.
    pub fn plan_fm_exclusion(
        channel_json: &[u8],
        guard_hz: FrequencyHz,
    ) -> Result<Option<FmExclusionPlan>> {
        let channel = Fields::read(
            Self::bounded_json(channel_json)?,
            "/channel",
            CHANNEL_FIELDS,
        )?;
        if guard_hz > FM_HZ[0] {
            return Err(Error::invalid("geometry.fm_guard", "/guard_hz"));
        }
        let requested_hz = [FM_HZ[0] - guard_hz, FM_HZ[1] + guard_hz];
        let (geometry, planned) = Geometry::resolve(&channel, Some(requested_hz))?;
        let spacing = geometry.mode.spacing_hz();
        Ok(planned.map(|centers_hz| FmExclusionPlan {
            requested_hz,
            centers_hz,
            edges_hz: centers_hz.map(|center| center - spacing / 2),
            excluded_carriers: ((centers_hz[1] - centers_hz[0]) / spacing) as usize,
            remaining_minislots: geometry.slots.len(),
        }))
    }
}

/// Keep complete slots from each adjacent run's outer endpoint. Manual
/// boundaries restart slot packing and must never move with the preset.
pub(super) fn aligned_bins(
    bins: &[(Role, usize)],
    selected: [FrequencyHz; 2],
    mode: Numerology,
    protected: [FrequencyHz; 2],
) -> Result<Option<Range<usize>>> {
    let spacing = mode.spacing_hz();
    let [low, high] = selected.map(|center| center - spacing / 2);
    if protected[0] >= high || protected[1] <= low {
        return Ok(None);
    }
    let first = (protected[0].saturating_sub(low) / spacing) as usize;
    let end = (protected[1].min(high) - low).div_ceil(spacing) as usize;
    let eligible = |&(role, _): &(Role, usize)| role == Role::Eligible;
    if let Some(&(role, index)) = bins[first..end].iter().find(|bin| !eligible(bin)) {
        let name = if role == Role::Unused {
            "unused_bands"
        } else {
            "excluded_bands"
        };
        let mut error = Error::invalid("geometry.fm_overlap", format!("/channel/{name}/{index}"));
        error.cause = Some(format!(
            "FM protection overlaps {} row {}. Edit the row or clear FM protection.",
            name.replace('_', " "),
            index + 1
        ));
        return Err(error);
    }
    let width = mode.carriers_per_minislot();
    let left = bins[..first]
        .iter()
        .rev()
        .take_while(|bin| eligible(bin))
        .count();
    let right = bins[end..].iter().take_while(|bin| eligible(bin)).count();
    let aligned = first - left % width..end + right % width;
    if !bins[..aligned.start]
        .iter()
        .chain(&bins[aligned.end..])
        .any(eligible)
    {
        let mut error = Error::invalid("geometry.empty", "/channel");
        error.cause = Some(
            "FM protection leaves no complete minislots. Change the channel or reduce the guard."
                .into(),
        );
        return Err(error);
    }
    Ok(Some(aligned))
}
