/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Effective profile inspection across Basic, canonical, measured and baseband-only sessions.
mod common;
use docsis_ofdma::api::*;
use serde_json::{json, Value};
const BASIC: &[u8] =
    include_bytes!("../../../docs/development/features/simplified-ofdma/vectors/mixed-50khz.json");
const CANONICAL: &[u8] = include_bytes!(
    "../../../docs/development/features/simplified-ofdma/vectors/canonical-50khz.json"
);
fn view(session: &Simulation, iuc: docsis_ofdma::api::IntervalUsageCode) -> Value {
    serde_json::from_str(&session.inspect_profile(iuc).unwrap().to_json().unwrap()).unwrap()
}

#[test]
fn typed_configuration_exposes_only_native_bin_coordinates() {
    let mut session = Simulation::new(ExperimentOptions::default()).unwrap();
    assert_eq!(
        session.inspect_profile(5).unwrap_err().category(),
        ErrorCode::MissingSetting
    );
    let configuration = common::configuration(Numerology::Khz50, 6, 1, 2, 12);
    let receiver = ReceiverConfig::new(Estimator::FrameFlatLs, 0.02, 1e-12, 50).unwrap();
    session
        .configure(ExperimentConfig::new(configuration, 1, receiver).unwrap())
        .unwrap();
    let reading = view(&session, 5);
    for key in [
        "assigned_iucs",
        "carrier_centers_hz",
        "origin_hz",
        "physical_edges_hz",
        "overrides",
    ] {
        assert!(reading[key].is_null(), "{key}");
    }
    assert_eq!(
        reading["groups"][0]["physical_spans"],
        json!([{"first":128,"last":223}])
    );
    assert_eq!(reading["spans"][0]["role"], "excluded");
    assert_eq!(reading["spans"][1]["role"], "unallocated");
    assert_eq!(
        session.inspect_profile(10).unwrap_err().category(),
        ErrorCode::InvalidInput
    );
}

#[test]
fn canonical_and_captured_ucd_own_effective_rf_even_when_the_source_context_differs() {
    let original = ConfigurationDocument::from_json(CANONICAL).unwrap();
    let mut session = Simulation::new(ExperimentOptions::default()).unwrap();
    session.configure_document(original.clone()).unwrap();
    let canonical = view(&session, 13);
    assert_eq!(canonical["selected_iuc"], 5);
    assert_eq!(canonical["eligible_minislots"], 56);
    assert_eq!(canonical["carrier_centers_hz"][74], 58_000_000);
    assert_eq!(
        canonical["physical_edges_hz"],
        json!([57_975_000, 81_975_000])
    );
    assert!(canonical["overrides"].is_null());
    assert!(canonical["spans"]
        .as_array()
        .unwrap()
        .iter()
        .any(|span| span["source"] == "unknown_exclusion_provenance"));
    let mut resolved = original.clone();
    // A measured adapter may replace the original channel with the admitted captured UCD.
    const CAPTURED_OFFSET_HZ: u32 = 400_000;
    resolved.presets[0].channel.subcarrier_zero_hz += CAPTURED_OFFSET_HZ;
    let (config, options) = resolved.prepare().unwrap();
    let pre_capture_origin = original.presets[0].channel.subcarrier_zero_hz;
    session
        .configure_measured(
            MeasuredConfiguration::new(
                config,
                options,
                original,
                String::from(
                    r#"{"format":"merlin.upstream.measured-provenance","schema_version":1}"#,
                ),
            )
            .unwrap(),
        )
        .unwrap();
    let effective = view(&session, 13);
    assert_eq!(
        session.document().unwrap().presets[0]
            .channel
            .subcarrier_zero_hz,
        pre_capture_origin
    );
    assert_eq!(
        effective["origin_hz"],
        pre_capture_origin + CAPTURED_OFFSET_HZ
    );
    assert_eq!(
        effective["carrier_centers_hz"][74],
        58_000_000 + CAPTURED_OFFSET_HZ
    );
}

#[test]
fn advanced_edits_display_current_loading_and_only_matching_basic_provenance() {
    let basic = BasicOfdmaConfiguration::from_json(BASIC).unwrap();
    let mut session = Simulation::new(basic.options().clone()).unwrap();
    session.configure_basic(basic.clone()).unwrap();
    let original = view(&session, 5);
    let basic_view: Value =
        serde_json::from_str(&basic.inspect_profile(5).unwrap().to_json().unwrap()).unwrap();
    assert_eq!(
        original["carrier_centers_hz"],
        basic_view["carrier_centers_hz"]
    );
    assert_eq!(original["source_kind"], "basic");
    assert_eq!(original["overrides"].as_array().unwrap().len(), 2);
    let mut current = basic.document().clone();
    current.presets[0].channel.bursts[0]
        .data_profile
        .as_mut()
        .unwrap()[0]
        .modulation_index = 6;
    let mut options = basic.options().clone();
    options.timeout_ms += 1;
    let policy = ReceiverObservationPolicy::default();
    session
        .configure_basic_edit(current.clone(), options.clone(), policy)
        .unwrap();
    let changed = view(&session, 5);
    assert_eq!(changed["groups"][0]["modulation_index"], 6);
    assert_eq!(changed["spans"], original["spans"]);
    assert!(changed["overrides"].is_null());
    assert!(changed["default_modulation_index"].is_null());
    assert!(changed["field_origins"].is_null());
    assert_eq!(changed["options"]["timeout_ms"], options.timeout_ms);
    assert_eq!(changed["receiver_observations"]["maximum_frames"], 0);
    assert_eq!(view(&session, 13)["default_modulation_index"], 2);
    // Change only the RF origin. The retained Basic source must not relabel shifted frequencies.
    current.presets[0].channel.subcarrier_zero_hz += 50_000;
    session
        .configure_basic_edit(current, options, policy)
        .unwrap();
    let shifted = view(&session, 13);
    assert_eq!(shifted["origin_source"], "effective_ucd.subcarrier_zero_hz");
    assert_eq!(shifted["carrier_centers_hz"][74], 58_050_000);
    assert!(shifted["overrides"].is_null());
    assert_eq!(session.basic_source().unwrap().original_bytes(), BASIC);
}
