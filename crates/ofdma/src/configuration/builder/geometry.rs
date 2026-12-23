/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Convert RF center selectors to exact canonical masks and ordered physical minislots.
use super::{wire::Fields, BasicOfdmaError as Error, OperatingRegion, Result};
use crate::api::ErrorCode;
use crate::configuration::{ucd::Band, Numerology};
use serde::Serialize;

/// Hard ceilings from MULPI I25 TLVs 30/31 and Table 29.
pub(super) const MAX_BANDS: usize = 63;
pub(super) const MAX_MINISLOTS: usize = 237;
pub(super) const BAND_FIELDS: &[&str] = &["lower_frequency_hz", "upper_frequency_hz"];
pub(super) const CHANNEL_FIELDS: &[&str] = &[
    "lower_frequency_hz",
    "upper_frequency_hz",
    "subcarrier_spacing_khz",
    "subcarrier_zero_hz",
    "operating_region",
    "cyclic_prefix_samples",
    "rolloff_samples",
    "symbols_per_frame",
    "excluded_bands",
    "unused_bands",
];

/// Classifies the usable or unavailable role of a physical carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Role {
    FixedGuard,
    OutOfSpan,
    Excluded,
    Unused,
    Eligible,
}

/// Associates inclusive carrier indices with their assigned role and source.
#[derive(Clone, Debug, Serialize)]
pub(super) struct Span {
    pub first: usize,
    pub last: usize,
    pub role: Role,
    pub source: String,
}

/// Holds numerology, carrier centers, physical edges and minislot positions for a Basic recipe.
#[derive(Debug)]
pub(super) struct Geometry {
    pub mode: Numerology,
    pub origin: u32,
    pub origin_source: &'static str,
    pub selected: [u32; 2],
    pub active_centers: [u32; 2],
    pub edges: [u32; 2],
    pub slots: Vec<usize>,
    pub spans: Vec<Span>,
}

pub(super) fn bounds(fields: &Fields<'_>) -> Result<[u32; 2]> {
    Ok([
        fields.value(BAND_FIELDS[0], "geometry.hz")?,
        fields.value(BAND_FIELDS[1], "geometry.hz")?,
    ])
}

fn validate_interval(hz: [u32; 2], spacing: u32, path: &str) -> Result<()> {
    for (key, value) in BAND_FIELDS.iter().zip(hz) {
        if value % spacing != 0 {
            return Err(Error::invalid("geometry.raster", format!("{path}/{key}")).interval(hz));
        }
    }
    if hz[0] >= hz[1] {
        return Err(Error::invalid("geometry.empty_interval", path).interval(hz));
    }
    Ok(())
}

pub(super) fn interval_indices(
    hz: [u32; 2],
    spacing: u32,
    selected: [u32; 2],
    origin: u32,
    path: &str,
) -> Result<std::ops::Range<usize>> {
    validate_interval(hz, spacing, path)?;
    if hz[0] < selected[0] || hz[1] > selected[1] {
        return Err(Error::invalid("geometry.out_of_span", path).interval(hz));
    }
    Ok(((hz[0] - origin) / spacing) as usize..((hz[1] - origin) / spacing) as usize)
}

impl Geometry {
    pub(super) fn new(fields: &Fields<'_>) -> Result<Self> {
        Self::resolve(fields, None).map(|(geometry, _)| geometry)
    }

    pub(super) fn resolve(
        fields: &Fields<'_>,
        protected: Option<[u32; 2]>,
    ) -> Result<(Self, Option<[u32; 2]>)> {
        let mode = match fields.value::<u8>("subcarrier_spacing_khz", "geometry.spacing")? {
            25 => Numerology::Khz25,
            50 => Numerology::Khz50,
            _ => {
                return Err(Error::invalid(
                    "geometry.spacing",
                    fields.path("subcarrier_spacing_khz"),
                ))
            }
        };
        let input = bounds(fields)?;
        let spacing = mode.spacing_hz();
        validate_interval(input, spacing, "/channel")?;
        let guard = mode.fixed_guard_bins();
        let (origin, origin_source) = match fields.optional("subcarrier_zero_hz", "geometry.hz")? {
            Some(value) => (value, "/channel/subcarrier_zero_hz"),
            None => (
                input[0]
                    .checked_sub(guard as u32 * spacing)
                    .ok_or_else(|| {
                        Error::invalid("geometry.origin", fields.path(BAND_FIELDS[0]))
                            .interval(input)
                    })?,
                "template.first_permitted_bin",
            ),
        };
        if origin % spacing != 0 {
            return Err(Error::invalid(
                "geometry.raster",
                fields.path("subcarrier_zero_hz"),
            ));
        }
        let n = mode.fft_len();
        if origin > input[0] {
            return Err(Error::invalid("geometry.fft_fit", "/channel").interval(input));
        }
        let inside = interval_indices(input, spacing, input, origin, "/channel")?;
        if inside.start < guard || inside.end > n - guard {
            return Err(Error::invalid("geometry.fft_fit", "/channel").interval(input));
        }
        // Role plus source index preserves touching original bands through canonical union.
        let mut markers = vec![(Role::OutOfSpan, 0); n];
        markers[..guard].fill((Role::FixedGuard, 0));
        markers[n - guard..].fill((Role::FixedGuard, 0));
        markers[inside.clone()].fill((Role::Eligible, 0));
        let mut excluded_intervals = Vec::new();
        let mut unused_intervals = Vec::new();
        for (name, role, intervals) in [
            ("excluded_bands", Role::Excluded, &mut excluded_intervals),
            ("unused_bands", Role::Unused, &mut unused_intervals),
        ] {
            for (index, raw) in fields.array::<MAX_BANDS>(name)?.into_iter().enumerate() {
                let path = format!("/channel/{name}/{index}");
                let hz = bounds(&Fields::read(raw, &path, BAND_FIELDS)?)?;
                let range = interval_indices(hz, spacing, input, origin, &path)?;
                if markers[range.clone()]
                    .iter()
                    .any(|&(present, _)| present != Role::Eligible)
                {
                    return Err(Error::invalid("geometry.band_overlap", path).interval(hz));
                }
                intervals.push(hz);
                markers[range].fill((role, index));
            }
        }
        let mut planned = None;
        if let Some(edges) = protected {
            if let Some(range) =
                super::fm::aligned_bins(&markers[inside.clone()], input, mode, edges)?
            {
                let index = excluded_intervals.len();
                if index >= MAX_BANDS {
                    return Err(Error::new(
                        ErrorCode::ResourceLimit,
                        "document.array",
                        "/channel/excluded_bands",
                    ));
                }
                let centers = [range.start, range.end].map(|i| input[0] + i as u32 * spacing);
                markers[inside][range].fill((Role::Excluded, index));
                excluded_intervals.push(centers);
                planned = Some(centers);
            }
        }
        let excluded: Vec<_> = markers
            .iter()
            .map(|&(role, _)| !matches!(role, Role::Eligible | Role::Unused))
            .collect();
        let unused: Vec<_> = markers
            .iter()
            .map(|&(role, _)| role == Role::Unused)
            .collect();
        let first = excluded
            .iter()
            .position(|v| !*v)
            .ok_or_else(|| Error::invalid("geometry.empty", "/channel"))?;
        let last = excluded
            .iter()
            .rposition(|v| !*v)
            .expect("first nonexcluded center exists");
        let center = |bin: usize| {
            origin
                .checked_add((bin as u32) * spacing)
                .ok_or_else(|| Error::invalid("geometry.fft_fit", "/channel").interval(input))
        };
        let active_centers = [center(first)?, center(last)?];
        let edges = [
            active_centers[0].checked_sub(spacing / 2),
            active_centers[1].checked_add(spacing / 2),
        ];
        let region =
            fields.optional::<OperatingRegion>("operating_region", "geometry.operating_region")?;
        let [minimum, maximum] = region.unwrap_or(OperatingRegion::HighSplit).edges_hz();
        let edges = match edges {
            [Some(low), Some(high)] if low >= minimum && high <= maximum => [low, high],
            _ => {
                let mut error =
                    Error::invalid("geometry.operating_band", "/channel").interval(input);
                error.cause = Some(format!(
                    "Both physical edges must lie between {minimum} and {maximum} Hz."
                ));
                return Err(error);
            }
        };
        let slots = mode.slot_starts(&excluded, &unused).map_err(|end| {
            let (pointer, interval) = match markers.get(end) {
                Some((Role::Excluded, index)) => (
                    format!("/channel/excluded_bands/{index}/lower_frequency_hz"),
                    excluded_intervals[*index],
                ),
                Some((Role::Unused, index)) => (
                    format!("/channel/unused_bands/{index}/lower_frequency_hz"),
                    unused_intervals[*index],
                ),
                _ => (fields.path("upper_frequency_hz"), input),
            };
            Error::invalid("geometry.partial_minislot", pointer).interval(interval)
        })?;
        if slots.is_empty() || slots.len() > MAX_MINISLOTS {
            return Err(Error::invalid("geometry.minislots", "/channel").interval(input));
        }
        let mut spans = Vec::new();
        let mut start = 0;
        while start < n {
            let marker = markers[start];
            let len = markers[start..]
                .iter()
                .take_while(|&&m| m == marker)
                .count();
            let source = match marker {
                (Role::FixedGuard, _) => "phy.fixed_fft_guard".into(),
                (Role::Excluded, index) => format!("/channel/excluded_bands/{index}"),
                (Role::Unused, index) => format!("/channel/unused_bands/{index}"),
                _ => "/channel".into(),
            };
            spans.push(Span {
                first: start,
                last: start + len - 1,
                role: marker.0,
                source,
            });
            start += len;
        }
        Ok((
            Self {
                mode,
                origin,
                origin_source,
                selected: input,
                active_centers,
                edges,
                slots,
                spans,
            },
            planned,
        ))
    }

    pub(super) fn bands(&self, unused: bool) -> Result<Vec<Band>> {
        let mut output: Vec<Band> = Vec::new();
        for span in &self.spans {
            let selected = if unused {
                span.role == Role::Unused
            } else {
                matches!(
                    span.role,
                    Role::Excluded | Role::OutOfSpan | Role::FixedGuard
                )
            };
            if selected {
                if let Some(previous) = output.last_mut() {
                    if usize::from(previous.last) + 1 == span.first {
                        previous.last = span.last as u16;
                        continue;
                    }
                }
                output.push(Band {
                    first: span.first as u16,
                    last: span.last as u16,
                });
            }
        }
        if output.len() > MAX_BANDS {
            return Err(Error::new(
                ErrorCode::ResourceLimit,
                "geometry.band_count",
                "/channel",
            ));
        }
        Ok(output)
    }
}
