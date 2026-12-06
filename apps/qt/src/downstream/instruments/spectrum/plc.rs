/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! PLC bounds from the frozen physical layout, projected onto the displayed frequency grid.
use crate::shared::presentation::constants::NORMALIZED_AXIS_CENTER;
use merlin::{common::rf::FftBinSpacingHz, downstream::PhysicalLayoutView};
use serde_json::{json, Value};

/// Annotates a validated spectrum viewport with one first-to-last PLC region.
///
/// # Arguments
/// * `view` - Presentation JSON that receives the band and its summary.
/// * `layout` - Frozen physical carrier roles for the displayed observation.
/// * `start`, `count` - Absolute first bin and count on the displayed grid.
/// * `bin_spacing_hz` - Displayed grid spacing relative to the common frequency origin.
///
/// # Returns
/// An empty overlay for an empty PLC range or disjoint viewport. A one-bin
/// viewport places its carrier at the same midpoint as the raw FFT sample.
pub(crate) fn annotate(
    view: &mut Value,
    layout: &PhysicalLayoutView,
    start: usize,
    count: usize,
    bin_spacing_hz: FftBinSpacingHz,
) {
    view["bands"] = json!([]);
    view["plc_summary"] = json!("");
    if count == 0 || layout.plc_first_bin >= layout.plc_end_exclusive {
        return;
    }
    let first = layout.plc_first_bin;
    let last = layout.plc_end_exclusive - 1;
    let analysis_bins_per_carrier = f64::from(layout.spacing_hz) / f64::from(bin_spacing_hz);
    let first_visible = start as f64;
    let span = (count - 1) as f64;
    let left_bin = (f64::from(first) * analysis_bins_per_carrier).max(first_visible);
    let right_bin = (f64::from(last) * analysis_bins_per_carrier).min(first_visible + span);
    if left_bin > right_bin {
        return;
    }
    let (left, right) = if count == 1 {
        (NORMALIZED_AXIS_CENTER, NORMALIZED_AXIS_CENTER)
    } else {
        (
            (left_bin - first_visible) / span,
            (right_bin - first_visible) / span,
        )
    };
    view["bands"] = json!([{"first":left,"last":right,"label":"PLC"}]);
    view["plc_summary"] = json!(format!("PLC shaded · first–last bins {first}–{last}"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use merlin::downstream::{
        Dpd, NamedCapture, ProfileId, SubcarrierSpacing, TransmissionConfiguration,
        TransmissionSettings,
    };

    fn layout(spacing: SubcarrierSpacing, divisor: u16, first: u16) -> PhysicalLayoutView {
        let transmission = TransmissionConfiguration::new(TransmissionSettings {
            subcarrier_spacing: spacing,
            ..Default::default()
        })
        .unwrap();
        let neighborhood = first - 112 / divisor..first + 128 / divisor;
        let additional: Vec<_> = (0..60)
            .map(|offset| (480 + 120 * offset) / divisor)
            .filter(|bin| !neighborhood.contains(bin))
            .take(48)
            .collect();
        let mut source: Value = serde_json::from_slice(include_bytes!(
            "../../../../../../examples/measurements/downstream/single-channel/modulation_profile.json"
        ))
        .unwrap();
        let templates = source["profiles"][0]["schemes"].as_array().unwrap().clone();
        let mut schemes: Vec<Value> = vec![];
        for bin in 296 / divisor..7896 / divisor {
            let role = if (first..first + 16 / divisor).contains(&bin) {
                "plc"
            } else if additional.contains(&bin) {
                "continuous_pilot"
            } else {
                "data"
            };
            if let Some(previous) = schemes
                .last_mut()
                .filter(|previous| previous["carrier_type"] == role)
            {
                previous["num_subcarriers"] =
                    json!(previous["num_subcarriers"].as_u64().unwrap() + 1);
            } else {
                let mut scheme = templates
                    .iter()
                    .find(|scheme| scheme["carrier_type"] == role)
                    .unwrap()
                    .clone();
                scheme["num_subcarriers"] = json!(1);
                schemes.push(scheme);
            }
        }
        source["subcarrier_zero_frequency"] = json!(100_000_000);
        source["first_active_subcarrier_index"] = json!(296 / divisor);
        source["subcarrier_spacing"] = json!(spacing.frequency_hz());
        source["num_profiles"] = json!(1);
        source["profiles"] = json!([{"profile_id":0,"schemes":schemes}]);
        let profile = Dpd::from_bytes(
            &NamedCapture::new("original-grid", serde_json::to_vec(&source).unwrap()).unwrap(),
            ProfileId::new(0).unwrap(),
        )
        .unwrap();
        transmission
            .physical_layout(&profile, 0, 0, 0)
            .unwrap()
            .layout
    }

    #[test]
    fn plc_bounds_follow_spacing_layout_and_clipped_viewports() {
        for (spacing, divisor) in [(SubcarrierSpacing::Khz25, 1), (SubcarrierSpacing::Khz50, 2)] {
            for first in [4112 / divisor, 4352 / divisor] {
                // Same independent original PLC/pilot/grid fixture, through public admission.
                let layout = layout(spacing, divisor, first);
                let last = first + 16 / divisor - 1;
                let count = layout.fft_bins;
                let mut full = json!({});
                annotate(&mut full, &layout, 0, count, layout.spacing_hz);
                assert_eq!(
                    full["bands"][0]["first"],
                    json!(f64::from(first) / (count - 1) as f64)
                );
                assert_eq!(
                    full["bands"][0]["last"],
                    json!(f64::from(last) / (count - 1) as f64)
                );
                // Independent 30 kHz RBW analyzer uses 6.25 kHz FFT bins at either PHY spacing.
                let analysis_spacing_hz = 6250;
                let analysis_bins_per_carrier = 4 * usize::from(divisor);
                let mut psd = json!({});
                annotate(
                    &mut psd,
                    &layout,
                    (usize::from(first) - 1) * analysis_bins_per_carrier,
                    2 * analysis_bins_per_carrier + 1,
                    analysis_spacing_hz,
                );
                assert_eq!(
                    psd["bands"],
                    json!([{"first":0.5,"last":1.0,"label":"PLC"}])
                );
                let mut partial = json!({});
                annotate(
                    &mut partial,
                    &layout,
                    usize::from(first + 2),
                    32,
                    layout.spacing_hz,
                );
                assert_eq!(partial["bands"][0]["first"], 0.0);
                assert_eq!(
                    partial["bands"][0]["last"],
                    json!(f64::from(last - first - 2) / 31.0)
                );
                let mut outside = json!({});
                annotate(
                    &mut outside,
                    &layout,
                    usize::from(last + 1),
                    32,
                    layout.spacing_hz,
                );
                assert_eq!(outside["bands"], json!([]));
            }
        }
    }
}
