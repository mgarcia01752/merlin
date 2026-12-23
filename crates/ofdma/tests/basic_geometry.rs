/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Independent edge, minislot and bandwidth oracles for the public Basic builder.
use docsis_ofdma::api::{BasicOfdmaConfiguration, BasicOfdmaError};
use serde_json::{json, Value};

const MHZ: u32 = 1_000_000;
const SLOT_HZ: u32 = 400_000; // One complete ordinary minislot spans 400 kHz in both modes.
const BASE_LOW: u32 = 58 * MHZ;

fn recipe(spacing: u32, low: u32, width: u32) -> Value {
    json!({"format":"merlin.ofdma","schema_version":1,
        "channel":{"lower_frequency_hz":low,"upper_frequency_hz":low+width,"subcarrier_spacing_khz":spacing},
        "iuc_profiles":[{"iuc":13,"default_modulation":"qpsk","default_pilot_pattern":if spacing==25{8}else{1}}],
        "simulation":{"selected_iuc":13,"frames":1}})
}
fn decode(source: &Value) -> Result<BasicOfdmaConfiguration, BasicOfdmaError> {
    BasicOfdmaConfiguration::from_json(&serde_json::to_vec(source).unwrap())
}
fn read(source: &Value) -> Value {
    let profile = decode(source).unwrap().inspect_profile(13).unwrap();
    serde_json::from_str(&profile.to_json().unwrap()).unwrap()
}

#[test]
fn both_fft_ends_rf_edges_and_invalid_unsigned_intervals() {
    for (spacing, n, guard) in [(25, 4096, 148), (50, 2048, 74)] {
        let delta = spacing * 1000;
        // Pin origins independently at first and last permitted carrier positions.
        let low = 150 * MHZ;
        let width = 24 * MHZ;
        let mut request = recipe(spacing, low, width);
        let at_left = low - guard * delta;
        assert_eq!(read(&request)["origin_hz"], at_left);
        request["channel"]["subcarrier_zero_hz"] = json!(at_left + delta);
        assert_eq!(decode(&request).unwrap_err().field, "geometry.fft_fit");
        let at_right = low + width - (n - guard) * delta;
        request["channel"]["subcarrier_zero_hz"] = json!(at_right);
        let view = read(&request);
        assert_eq!(view["origin_hz"], at_right);
        assert_eq!(
            view["groups"][0]["physical_spans"][0]["last"],
            n - guard - 1
        );
        request["channel"]["subcarrier_zero_hz"] = json!(at_right - delta);
        assert_eq!(decode(&request).unwrap_err().field, "geometry.fft_fit");
        for bad in [low, low - SLOT_HZ] {
            request["channel"]["upper_frequency_hz"] = json!(bad);
            assert_eq!(
                decode(&request).unwrap_err().field,
                "geometry.empty_interval"
            );
        }
        assert_eq!(
            decode(&recipe(spacing, 0, width)).unwrap_err().field,
            "geometry.origin"
        );
        assert_eq!(
            decode(&recipe(spacing, 5 * MHZ, width)).unwrap_err().field,
            "geometry.operating_band"
        );
        assert!(decode(&recipe(spacing, 5 * MHZ + delta, width)).is_ok());
        assert_eq!(
            decode(&recipe(spacing, 180 * MHZ + delta, width))
                .unwrap_err()
                .field,
            "geometry.operating_band"
        );
        let mut outside = recipe(spacing, BASE_LOW, width);
        outside["channel"]["unused_bands"] =
            json!([{"lower_frequency_hz":BASE_LOW-SLOT_HZ,"upper_frequency_hz":BASE_LOW}]);
        assert_eq!(decode(&outside).unwrap_err().field, "geometry.out_of_span");
    }
}

#[test]
fn true_bandwidth_with_internal_holes_controls_frame_symbol_thresholds() {
    // PHY I20 Table 51. Include an exclusion so sum of eligible spans differs
    // from the physical edge separation used by the normative threshold.
    for (spacing, maxima) in [(25, [18, 12, 9]), (50, [36, 24, 18])] {
        for (width, maximum) in [
            (48 * MHZ - SLOT_HZ, maxima[0]),
            (48 * MHZ, maxima[1]),
            (72 * MHZ - SLOT_HZ, maxima[1]),
            (72 * MHZ, maxima[2]),
        ] {
            let mut request = recipe(spacing, BASE_LOW, width);
            request["channel"]["excluded_bands"] = json!([{"lower_frequency_hz":BASE_LOW+SLOT_HZ,"upper_frequency_hz":BASE_LOW+2*SLOT_HZ}]);
            request["channel"]["symbols_per_frame"] = json!(maximum);
            let canonical = decode(&request).unwrap();
            assert_eq!(
                canonical.document().presets[0]
                    .channel
                    .encompassed_bandwidth_hz,
                width
            );
            let waveform = canonical.document().presets[0].channel.waveform().unwrap();
            assert_eq!(waveform.frame_symbol_limits(), [6, maximum]);
            for count in [5, 6] {
                request["channel"]["symbols_per_frame"] = json!(count);
                assert_eq!(decode(&request).is_ok(), count == 6);
            }
            request["channel"]["symbols_per_frame"] = json!(maximum + 1);
            let failed = decode(&request).unwrap_err();
            assert_eq!(failed.pointer, "/channel/symbols_per_frame");
        }
    }
}

#[test]
fn crossing_a_hole_preserves_two_physical_spans_but_input_overlaps_still_reject() {
    for (spacing, pattern) in [(25, 8), (50, 1)] {
        let mut request = recipe(spacing, BASE_LOW, 24 * MHZ);
        request["channel"]["excluded_bands"] =
            json!([{"lower_frequency_hz":62*MHZ,"upper_frequency_hz":62_800_000}]);
        let override_band = |low, high| json!({"lower_frequency_hz":low,"upper_frequency_hz":high,"modulation":"64qam","pilot_pattern":pattern});
        request["iuc_profiles"][0]["frequency_overrides"] =
            json!([override_band(61_600_000, 63_200_000)]);
        let view = read(&request);
        assert_eq!(view["groups"][1]["count"], 2);
        assert_eq!(
            view["groups"][1]["physical_spans"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        request["iuc_profiles"][0]["frequency_overrides"] = json!([
            override_band(61_600_000, 62_500_000),
            override_band(62_400_000, 63_200_000)
        ]);
        let error = decode(&request).unwrap_err();
        assert_eq!(error.field, "profile.override_overlap");
        assert_eq!(error.interval, Some([62_400_000, 63_200_000]));
    }
}

#[test]
fn one_loaded_minislot_in_a_short_frame_is_a_real_nontransmitting_grant() {
    for (spacing, pattern) in [(25, 8), (50, 1)] {
        let mut request = recipe(spacing, BASE_LOW, 24 * MHZ);
        let profile = &mut request["iuc_profiles"][0];
        profile["default_modulation"] = json!("zero");
        profile["default_pilot_pattern"] = json!(0);
        profile["frequency_overrides"] = json!([{"lower_frequency_hz":BASE_LOW,"upper_frequency_hz":BASE_LOW+SLOT_HZ,"modulation":"qpsk","pilot_pattern":pattern}]);
        let error = decode(&request).unwrap_err();
        assert_eq!(error.field, "grant.no_transmit");
        assert_eq!(error.iuc, Some(13));
    }
}

fn fm(
    source: &Value,
    guard: u32,
) -> Result<Option<docsis_ofdma::api::FmExclusionPlan>, BasicOfdmaError> {
    BasicOfdmaConfiguration::plan_fm_exclusion(
        &serde_json::to_vec(&source["channel"]).unwrap(),
        guard,
    )
}

#[test]
fn guarded_fm_clips_to_high_split_and_round_trips_the_explicit_row() {
    for (spacing, first, removed) in [(25, 5_025_000, 480), (50, 5_050_000, 240)] {
        let mut source = recipe(spacing, first, 94_800_000);
        let plan = fm(&source, 100_000).unwrap().unwrap();
        assert_eq!(plan.requested_hz, [87_900_000, 108_100_000]);
        assert_eq!(plan.centers_hz, [first + 82_800_000, first + 94_800_000]);
        assert_eq!(plan.excluded_carriers, removed);
        assert_eq!(plan.remaining_minislots, 207);
        assert_eq!(
            plan.edges_hz,
            [87_800_000 + spacing * 500, 99_800_000 + spacing * 500]
        );
        source["channel"]["excluded_bands"] = json!([{
            "lower_frequency_hz":plan.centers_hz[0], "upper_frequency_hz":plan.centers_hz[1]
        }]);
        let view = read(&source);
        assert_eq!(
            view["physical_edges_hz"],
            json!([first - spacing * 500, plan.edges_hz[0]])
        );
        assert_eq!(fm(&source, 0).unwrap_err().field, "geometry.fm_overlap");
    }
}

#[test]
fn fm_uses_physical_intersections_and_keeps_each_side_complete() {
    let below = recipe(50, 64 * MHZ, 24 * MHZ);
    assert_eq!(fm(&below, 25_000).unwrap(), None);
    assert_eq!(
        fm(&below, 25_001).unwrap().unwrap().centers_hz,
        [87_600_000, 88_000_000]
    );
    let above = recipe(50, 108_050_000, 24 * MHZ);
    assert_eq!(fm(&above, 25_000).unwrap(), None);
    assert_eq!(
        fm(&above, 25_001).unwrap().unwrap().edges_hz,
        [108_025_000, 108_425_000]
    );
    let inside = recipe(50, 96 * MHZ, 24 * MHZ);
    assert_eq!(
        fm(&inside, 0).unwrap().unwrap().centers_hz,
        [96_000_000, 108_400_000]
    );
    let across = recipe(50, 60 * MHZ, 80 * MHZ);
    let plan = fm(&across, 100_000).unwrap().unwrap();
    assert_eq!(plan.centers_hz, [87_600_000, 108_400_000]);
    assert_eq!(plan.remaining_minislots, 148);
    assert_eq!(
        fm(&recipe(25, 90 * MHZ, 12 * MHZ), 0).unwrap_err().field,
        "geometry.empty"
    );
    assert_eq!(fm(&above, u32::MAX).unwrap_err().field, "geometry.fm_guard");
}

#[test]
fn fm_respects_manual_slot_origins_and_reports_conflicts() {
    let mut source = recipe(50, 60 * MHZ, 80 * MHZ);
    source["channel"]["excluded_bands"] =
        json!([{"lower_frequency_hz":64000000,"upper_frequency_hz":64100000}]);
    source["channel"]["unused_bands"] =
        json!([{"lower_frequency_hz":119900000,"upper_frequency_hz":120000000}]);
    let plan = fm(&source, 0).unwrap().unwrap();
    assert_eq!(plan.centers_hz, [87_700_000, 108_300_000]);
    assert_eq!(plan.remaining_minislots, 148);
    source["channel"]["excluded_bands"]
        .as_array_mut()
        .unwrap()
        .push(json!({"lower_frequency_hz":87700000,"upper_frequency_hz":108300000}));
    read(&source);
    source["channel"]["excluded_bands"]
        .as_array_mut()
        .unwrap()
        .pop();
    source["channel"]["unused_bands"][0]["lower_frequency_hz"] = json!(105000000);
    let conflict = fm(&source, 0).unwrap_err();
    assert_eq!(conflict.pointer, "/channel/unused_bands/0");
    assert_eq!(conflict.field, "geometry.fm_overlap");
}
