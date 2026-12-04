/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Independent physical-grid/effect anchors for synthetic CMTS file design.
use docsis_ofdma::api::{ConfigurationDocument, ErrorCode};
use pnm_input::{
    upstream::{SyntheticRxmerCapture, SyntheticRxmerRequest, SyntheticRxmerValues},
    RxmerRecipe,
};
use serde_json::{json, Value};

const BASELINE: &str =
    include_str!("../../../examples/measurements/upstream/rxmer/generated/us-50khz.json");
const CONFIGURATION: &[u8] = include_bytes!("../../../examples/cli/upstream/us-50khz.json");

fn request(count: usize) -> SyntheticRxmerRequest {
    let mut request: SyntheticRxmerRequest = serde_json::from_str(BASELINE).unwrap();
    request.values = SyntheticRxmerValues::Flat {
        mer_db: 40.0,
        count,
        missing_subcarriers: vec![],
    };
    request
}

fn designed(request: &SyntheticRxmerRequest, recipe: Value) -> SyntheticRxmerCapture {
    SyntheticRxmerCapture::design(
        request,
        &serde_json::from_value::<RxmerRecipe>(recipe).unwrap(),
    )
    .unwrap()
}

#[test]
fn literal_tilt_ripple_and_notch_use_actual_upstream_frequency_grid() {
    // First physical carrier 128 at 50 kHz above 5 MHz is 11.4 MHz.
    let tilt = designed(
        &request(4),
        json!({"tilt":{"scope":{"mode":"all"},"tilt_db":-3.0}}),
    );
    assert_eq!(
        tilt.capture().readings_db(),
        &[Some(40.0), Some(39.0), Some(38.0), Some(37.0)]
    );
    let ripple = designed(
        &request(5),
        json!({"ripple":{"scope":{"mode":"all"},"peak_to_peak_db":4.0,"spacing":{"mode":"frequency","spacing_hz":100000}}}),
    );
    assert_eq!(
        ripple.capture().readings_db(),
        &[Some(42.0), Some(38.0), Some(42.0), Some(38.0), Some(42.0)]
    );
    let notch = designed(
        &request(5),
        json!({"notch":{"scope":{"mode":"all"},"center_hz":11500000,"bandwidth_hz":100000,"edge_hz":0,"depth_db":20.0}}),
    );
    assert_eq!(
        notch.capture().readings_db(),
        &[Some(40.0), Some(20.0), Some(20.0), Some(20.0), Some(40.0)]
    );
}

#[test]
fn original_precision_precedes_wire_rounding_and_recipe_keeps_provenance() {
    let mut source = request(2);
    source.values = SyntheticRxmerValues::Samples {
        readings_db: vec![Some(40.125), None],
    };
    let original = serde_json::to_value(&source).unwrap();
    let output = designed(
        &source,
        json!({"tilt":{"scope":{"mode":"all"},"tilt_db":-1.0}}),
    );
    assert_eq!(output.capture().raw_readings(), &[161, 255]);
    let artifact: Value = serde_json::from_str(&output.to_json().unwrap()).unwrap();
    assert_eq!(
        artifact["design"]["request"]["values"]["readings_db"],
        json!([40.125, null])
    );
    assert_eq!(artifact["origin"], "synthetic");
    assert_eq!(artifact["measurement_performed"], false);
    assert_eq!(serde_json::to_value(&source).unwrap(), original);
}

#[test]
fn seeded_offsets_preserve_gaps_and_repeat_for_both_spacings() {
    let recipe: RxmerRecipe =
        serde_json::from_value(json!({"random_variation":{"standard_deviation_db":1.5,"seed":41}}))
            .unwrap();
    for spacing in [25, 50] {
        let mut source = request(64);
        source.subcarrier_spacing_khz = spacing;
        let full = SyntheticRxmerCapture::design(&source, &recipe).unwrap();
        source.values = SyntheticRxmerValues::Flat {
            mer_db: 40.0,
            count: 64,
            missing_subcarriers: vec![130],
        };
        let gaps = SyntheticRxmerCapture::design(&source, &recipe).unwrap();
        assert_eq!(gaps.capture().readings_db()[2], None);
        for index in 0..64 {
            if index != 2 {
                assert_eq!(
                    gaps.capture().readings_db()[index],
                    full.capture().readings_db()[index]
                );
            }
        }
        assert_eq!(
            gaps.to_json().unwrap(),
            SyntheticRxmerCapture::design(&source, &recipe)
                .unwrap()
                .to_json()
                .unwrap()
        );
    }
}

#[test]
fn bad_versions_effects_grids_scopes_and_limits_reject_without_mutation() {
    let source = request(4);
    let original = SyntheticRxmerCapture::generate(&source)
        .unwrap()
        .to_json()
        .unwrap();
    for recipe in [
        json!({"tilt":{"scope":{"mode":"range","first":1,"last":2},"tilt_db":1}}),
        json!({"random_variation":{"standard_deviation_db":21,"seed":1}}),
        json!({"notch":{"scope":{"mode":"all"},"center_hz":1,"bandwidth_hz":10,"edge_hz":0,"depth_db":1}}),
    ] {
        let recipe: RxmerRecipe = serde_json::from_value(recipe).unwrap();
        assert_eq!(
            SyntheticRxmerCapture::design(&source, &recipe)
                .unwrap_err()
                .category(),
            ErrorCode::InvalidInput
        );
    }
    let mut envelope = json!({"format":"merlin.upstream.rxmer-design","schema_version":1,"request":source,"recipe":{}});
    assert!(SyntheticRxmerCapture::design_from_json(&envelope.to_string()).is_ok());
    envelope["schema_version"] = json!(2);
    assert_eq!(
        SyntheticRxmerCapture::design_from_json(&envelope.to_string())
            .unwrap_err()
            .category(),
        ErrorCode::UnsupportedCapability
    );
    envelope["schema_version"] = json!(1);
    envelope["unknown"] = json!(true);
    assert!(SyntheticRxmerCapture::design_from_json(&envelope.to_string()).is_err());
    assert_eq!(
        SyntheticRxmerCapture::design_from_json(&" ".repeat(262145))
            .unwrap_err()
            .category(),
        ErrorCode::ResourceLimit
    );
    let mut overflow = source.clone();
    overflow.subcarrier_zero_hz = u32::MAX;
    assert!(SyntheticRxmerCapture::design(&overflow, &RxmerRecipe::default()).is_err());
    assert_eq!(
        SyntheticRxmerCapture::generate(&source)
            .unwrap()
            .to_json()
            .unwrap(),
        original
    );
}

#[test]
fn applying_design_preserves_source_and_validates_coverage_and_directional_combinations() {
    let document = ConfigurationDocument::from_json(CONFIGURATION).unwrap();
    let original = document.to_json().unwrap();
    let mut source = request(2048);
    source.first_active_subcarrier = 0;
    source.subcarrier_zero_hz = 0;
    let output = SyntheticRxmerCapture::design(&source, &RxmerRecipe::default()).unwrap();
    let applied = output.apply_to_configuration(&document).unwrap();
    assert!(document.simulation.synthetic_rxmer.is_none());
    assert_eq!(document.to_json().unwrap(), original);
    assert_eq!(
        applied.simulation.source_seed,
        document.simulation.source_seed
    );
    assert_eq!(
        serde_json::to_value(&applied.presets).unwrap(),
        serde_json::to_value(&document.presets).unwrap()
    );
    assert_eq!(
        applied.simulation.synthetic_rxmer.as_ref().unwrap().sources[0]
            .mer_db
            .len(),
        2048
    );
    applied.prepare().unwrap();
    let mut incompatible = document.clone();
    incompatible.simulation.channel = Some(docsis_ofdma::api::ChannelConfig {
        taps: vec![docsis_ofdma::api::Iq { re: 2.0, im: 0.0 }],
        ..Default::default()
    });
    assert!(output.apply_to_configuration(&incompatible).is_err());
    source.subcarrier_spacing_khz = 25;
    assert!(designed(&source, json!({}))
        .apply_to_configuration(&document)
        .is_err());
    source.subcarrier_spacing_khz = 50;
    source.values = SyntheticRxmerValues::Flat {
        mer_db: 40.0,
        count: 4,
        missing_subcarriers: vec![],
    };
    assert!(designed(&source, json!({}))
        .apply_to_configuration(&document)
        .is_err());
}
