// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Operating envelopes for synthetic scheduled coaxial channels.
use crate::configuration::Numerology;
use merlin_dsp::types::rf::FrequencyHz;
use serde::{Deserialize, Serialize};

/// Operator-selected upstream split for the ordinary DOCSIS 3.1 Basic template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatingRegion {
    /// Conventional 5–42 MHz upstream split.
    LowSplit,
    /// Conventional 5–85 MHz upstream split.
    MidSplit,
    /// Conventional 5–204 MHz upstream split.
    HighSplit,
}

impl OperatingRegion {
    /// Returns the physical operating envelope in hertz, including both edges.
    ///
    /// A contained channel alone cannot identify which split the operator selected.
    pub fn edges_hz(self) -> [FrequencyHz; 2] {
        [
            5_000_000,
            match self {
                Self::LowSplit => 42_000_000,
                Self::MidSplit => 85_000_000,
                Self::HighSplit => 204_000_000,
            },
        ]
    }

    /// Places the widest contiguous whole-minislot channel at the lowest legal center.
    ///
    /// Returns half-open carrier-center bounds in hertz for a new synthetic channel.
    pub fn default_channel(self, mode: Numerology) -> [FrequencyHz; 2] {
        let [low, high] = self.edges_hz();
        let spacing = mode.spacing_hz();
        let first = (low + spacing / 2).div_ceil(spacing) * spacing;
        let available = high - (first - spacing / 2);
        let fft_width = (mode.fft_len() - 2 * mode.fixed_guard_bins()) as u32 * spacing;
        let slot = mode.carriers_per_minislot() as u32 * spacing;
        let width = available.min(mode.bandwidth_limits()[1]).min(fft_width);
        [first, first + (width / slot) * slot]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::configuration::BasicOfdmaConfiguration;
    use serde_json::{json, Value};

    #[test]
    fn region_defaults_fit_physical_edges_at_both_spacings() {
        for (region, width) in [
            (OperatingRegion::LowSplit, 36_800_000),
            (OperatingRegion::MidSplit, 79_600_000),
            (OperatingRegion::HighSplit, 94_800_000),
        ] {
            for mode in [Numerology::Khz25, Numerology::Khz50] {
                let [lower, upper] = region.default_channel(mode);
                assert_eq!(upper - lower, width);
                assert_eq!(lower, 5_000_000 + mode.spacing_hz());
                let mut recipe: Value = serde_json::from_str(include_str!(
                    "../../../../../examples/cli/upstream/basic-uniform-50khz.json"
                ))
                .unwrap();
                recipe["channel"] = json!({"lower_frequency_hz":lower,"upper_frequency_hz":upper,
                    "subcarrier_spacing_khz": mode.spacing_hz()/1000,"operating_region":region});
                if mode == Numerology::Khz25 {
                    for profile in recipe["iuc_profiles"].as_array_mut().unwrap() {
                        profile["default_pilot_pattern"] = json!(8);
                    }
                }
                let bytes = serde_json::to_vec(&recipe).unwrap();
                let admitted = BasicOfdmaConfiguration::from_json(&bytes).unwrap();
                assert_eq!(admitted.original_bytes(), bytes);
                recipe["channel"]["operating_region"] = json!("uhs_300");
                assert!(
                    BasicOfdmaConfiguration::from_json(&serde_json::to_vec(&recipe).unwrap())
                        .is_err()
                );
            }
        }
    }
}
