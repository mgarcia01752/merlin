/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! PHY I20 §7.2.5.2 exclusion limits over the exact proposed physical grid.
use super::*;
use std::ops::Range;
const MIN_REGION_HZ: u32 = 2 * HZ_PER_MHZ;
const REQUIRED_REGION_HZ: u32 = 22 * HZ_PER_MHZ;
// PHY I20 §7.2.5.2 expresses these limits as fractions of the indicated domain.
const INDIVIDUAL_REGION_DENOMINATOR: usize = 20;
const TOTAL_EXCLUSION_DENOMINATOR: usize = 5;
const INDIVIDUAL_WINDOW_LIMITS: [(u32, usize); 2] = [(6 * HZ_PER_MHZ, 20), (HZ_PER_MHZ, 5)];
const REGULATORY_EXCEPTIONS: [(u32, u32); 4] = [
    (121_400_000, 121_600_000),
    (156_750_000, 156_850_000),
    (242_950_000, 243_050_000),
    (405_925_000, 406_176_000),
];

pub(super) fn bins(grid: &FrequencyGrid, band: &CarrierBand) -> ApiResult<Range<u16>> {
    let start = bin(grid, band.start_hz, false)?;
    let end = bin(grid, band.end_hz, true)?;
    if end <= start {
        return Err(invalid("End frequency must be above start frequency."));
    }
    Ok(start..end)
}
pub(super) fn exclusions(design: &CmtsDesign, grid: &FrequencyGrid) -> ApiResult<Vec<u16>> {
    if design.exclusions.len() > grid.sample_count
        || design.excluded_centers_hz.len() > grid.sample_count
    {
        return Err(invalid("Too many exclusion records."));
    }
    let spacing = grid.spacing_hz;
    let mut excluded = vec![false; grid.sample_count];
    let mut isolated = vec![false; grid.sample_count];
    for band in &design.exclusions {
        let range = bins(grid, band)?;
        if band.end_hz - band.start_hz < HZ_PER_MHZ
            && !REGULATORY_EXCEPTIONS
                .iter()
                .any(|&(low, high)| band.start_hz >= low && band.end_hz <= high)
        {
            return Err(invalid(
                "Exclusion bands must span 1 MHz except in the designated regulatory bands.",
            ));
        }
        for physical in range {
            if std::mem::replace(
                &mut excluded[usize::from(physical - grid.first_subcarrier_index)],
                true,
            ) {
                return Err(invalid("Exclusions overlap."));
            }
        }
    }
    for &hz in &design.excluded_centers_hz {
        let offset = usize::from(bin(grid, hz, false)? - grid.first_subcarrier_index);
        if excluded[offset] || std::mem::replace(&mut isolated[offset], true) {
            return Err(invalid("Duplicate exclusion."));
        }
    }
    if excluded.first() == Some(&true)
        || excluded.last() == Some(&true)
        || isolated.first() == Some(&true)
        || isolated.last() == Some(&true)
    {
        return Err(invalid(
            "Internal exclusions must lie between active edge carriers.",
        ));
    }
    let mut regions = excluded
        .split(|band| *band)
        .filter(|region| !region.is_empty());
    let mut largest = 0;
    for region in &mut regions {
        let width = region.len() as u32 * spacing;
        if width < MIN_REGION_HZ {
            return Err(invalid(
                "Each contiguous modulation band must span at least 2 MHz.",
            ));
        }
        largest = largest.max(width);
    }
    if largest < REQUIRED_REGION_HZ {
        return Err(invalid(
            "At least one contiguous modulation band must span 22 MHz.",
        ));
    }
    // Prefix sums support exact per-region and sliding-window individual limits in linear time.
    let mut prefix = vec![0usize; grid.sample_count + 1];
    for (i, &single) in isolated.iter().enumerate() {
        prefix[i + 1] = prefix[i] + usize::from(single);
    }
    let mut start = 0;
    while start < grid.sample_count {
        if excluded[start] {
            start += 1;
            continue;
        }
        let end = start
            + excluded[start..]
                .iter()
                .position(|band| *band)
                .unwrap_or(grid.sample_count - start);
        if (prefix[end] - prefix[start]) * INDIVIDUAL_REGION_DENOMINATOR > end - start {
            return Err(invalid(
                "Individual exclusions exceed 5% of a modulation band.",
            ));
        }
        for (window_hz, factor) in INDIVIDUAL_WINDOW_LIMITS {
            let window = (window_hz / spacing) as usize;
            for right in start + window..=end {
                if (prefix[right] - prefix[right - window]) * factor > window {
                    return Err(invalid(
                        "Individual exclusions exceed the moving-window limit.",
                    ));
                }
            }
        }
        start = end;
    }
    let result: Vec<_> = excluded
        .iter()
        .zip(isolated)
        .enumerate()
        .filter(|(_, (&band, single))| band || *single)
        .map(|(i, _)| grid.first_subcarrier_index + i as u16)
        .collect();
    if result.len() * TOTAL_EXCLUSION_DENOMINATOR > grid.sample_count - 1 {
        return Err(invalid(
            "Exclusions exceed 20% of spanned modulation spectrum.",
        ));
    }
    Ok(result)
}
