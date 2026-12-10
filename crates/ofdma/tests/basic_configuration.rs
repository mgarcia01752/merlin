/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Independent M2 controls and byte-level rejection oracles for Basic v1.
use docsis_ofdma::api::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
macro_rules! vector {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../../docs/development/features/simplified-ofdma/vectors/",
            $name
        ))
    };
}
const CASES: [(&str, &[u8], &[u8]); 2] = [
    (
        "25",
        vector!("mixed-25khz.json"),
        vector!("canonical-25khz.json"),
    ),
    (
        "50",
        vector!("mixed-50khz.json"),
        vector!("canonical-50khz.json"),
    ),
];
fn expectations() -> Value {
    serde_json::from_slice(vector!("expectations.json")).unwrap()
}
fn build(value: &Value) -> Result<BasicOfdmaConfiguration, BasicOfdmaError> {
    BasicOfdmaConfiguration::from_json(&serde_json::to_vec(value).unwrap())
}
fn inspection(basic: &BasicOfdmaConfiguration, iuc: docsis_ofdma::api::IntervalUsageCode) -> Value {
    serde_json::from_str(&basic.inspect_profile(iuc).unwrap().to_json().unwrap()).unwrap()
}
fn recipe(index: usize) -> Value {
    serde_json::from_slice(CASES[index].1).unwrap()
}

#[test]
fn golden_canonical_and_physical_profiles_at_both_spacings() {
    let expected = expectations();
    for (spacing, source, canonical) in CASES {
        let basic = BasicOfdmaConfiguration::from_json(source).unwrap();
        assert!(BasicOfdmaConfiguration::is_basic_json(source));
        assert!(!BasicOfdmaConfiguration::is_basic_json(canonical));
        assert_eq!(basic.original_bytes(), source);
        assert_eq!(
            basic.original_sha256(),
            format!("{:x}", Sha256::digest(source))
        );
        assert_eq!(basic.document().original_bytes(), None);
        assert_eq!(
            serde_json::from_str::<Value>(&basic.document().to_json().unwrap()).unwrap(),
            serde_json::from_slice::<Value>(canonical).unwrap()
        );
        let oracle = &expected["expectations"][spacing];
        for iuc in [5, 13] {
            let view = inspection(&basic, iuc);
            for key in [
                "origin_hz",
                "fft_bins",
                "carriers_per_minislot",
                "active_centers_hz",
                "physical_edges_hz",
                "eligible_minislots",
            ] {
                assert_eq!(view[key], oracle[key], "{spacing}/{key}");
            }
            let spans: Vec<_> = view["groups"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|g| g["physical_spans"].as_array().unwrap())
                .map(|span| json!([span["first"], span["last"]]))
                .collect();
            assert_eq!(
                json!(spans),
                oracle[format!("iuc{iuc}_inclusive_physical_spans")]
            );
            assert_eq!(view["selected_iuc"], 5);
            assert_eq!(view["receiver_observations"]["maximum_frames"], 1);
            assert_eq!(
                view["receiver_observations"]["soft_metrics"]["maximum_word_llrs"],
                16_200
            );
            assert_eq!(
                view["options"]["retained_points"],
                basic.options().retained_points
            );
            assert_eq!(view["output"]["resource_grid"], true);
        }
        let invalid = basic.inspect_profile(10).unwrap_err();
        assert_eq!(invalid.iuc, Some(10));
        let retained = merlin_api::retention_support::retained_footprint(&basic).unwrap();
        assert!(retained.payload_bytes > source.len() + canonical.len());
        assert!(retained.shared_roots >= 4); // Recipe owner, original bytes and two inspected IUCs.
    }
}

fn single_fault(mut value: Value, patch: &Value) -> Value {
    for operation in patch.as_array().unwrap() {
        let path = operation["path"].as_str().unwrap();
        if operation["op"] == "replace" {
            *value.pointer_mut(path).unwrap() = operation["value"].clone();
        } else {
            let (parent, key) = path.rsplit_once('/').unwrap();
            let parent = value.pointer_mut(parent).unwrap();
            match operation["op"].as_str().unwrap() {
                "add" => parent[key] = operation["value"].clone(),
                "remove" => {
                    parent.as_array_mut().unwrap().remove(key.parse().unwrap());
                }
                other => panic!("unrecognized fixture edit {other}"),
            }
        }
    }
    value
}
fn diagnostic(error: BasicOfdmaError, case: &Value) {
    let encoded = serde_json::to_value(error).unwrap();
    for key in ["category", "field", "pointer"] {
        assert_eq!(
            encoded[key], case["expected"][key],
            "{}: {encoded}",
            case["id"]
        );
    }
}

#[test]
fn all_contract_patch_and_raw_byte_rejections() {
    let expected = expectations();
    for (spacing, source, _) in CASES {
        for case in expected["negative_cases_both_spacings"]
            .as_array()
            .unwrap()
            .iter()
            .chain([&expected["additional_negative_by_spacing"][spacing]])
        {
            let value = single_fault(serde_json::from_slice(source).unwrap(), &case["patch"]);
            diagnostic(build(&value).unwrap_err(), case);
        }
        for case in expected["raw_bytes_negative_both_spacings"]
            .as_array()
            .unwrap()
        {
            let mut bytes = source.to_vec();
            match case["operation"].as_str().unwrap() {
                "append_ascii_spaces_to_total_bytes" => {
                    bytes.resize(case["value"].as_u64().unwrap() as usize, b' ')
                }
                "insert_after_initial_open_brace" => {
                    bytes.splice(1..1, case["utf8"].as_str().unwrap().bytes());
                }
                other => panic!("unrecognized byte oracle {other}"),
            }
            assert!(BasicOfdmaConfiguration::is_basic_json(&bytes));
            diagnostic(
                BasicOfdmaConfiguration::from_json(&bytes).unwrap_err(),
                case,
            );
        }
    }
}

#[test]
fn table31_encoded_pairs_project_onto_six_physical_minislots() {
    let mut source = recipe(1);
    let oracle = expectations();
    let band = |low, high, order, pilot| json!({"lower_frequency_hz":low,"upper_frequency_hz":high,"modulation":order,"pilot_pattern":pilot});
    source["iuc_profiles"][0]["frequency_overrides"] = json!([
        band(58_000_000, 58_800_000, "64qam", 2),
        band(58_800_000, 59_200_000, "256qam", 1),
        band(59_200_000, 60_400_000, "1024qam", 2)
    ]);
    let basic = build(&source).unwrap();
    let groups = basic.document().presets[0].channel.bursts[0]
        .data_profile
        .as_ref()
        .unwrap();
    let mut bytes = Vec::new();
    let mut slots = 0;
    for (group, triple) in groups
        .iter()
        .zip(oracle["table31"]["groups"].as_array().unwrap())
    {
        assert_eq!(
            json!([
                group.modulation_index,
                group.pilot_pattern,
                group.additional_minislots
            ]),
            *triple
        );
        bytes.push(format!(
            "{:02X}",
            (group.modulation_index << 4) | group.pilot_pattern
        )); // MULPI Table 31 nibbles.
        bytes.push(format!("{:02X}", group.additional_minislots));
        slots += 1 + usize::from(group.additional_minislots);
    }
    assert_eq!(bytes.join(" "), oracle["table31"]["hex"]);
    assert_eq!(slots, oracle["table31"]["logical_slots"]);
}

#[test]
fn bounded_shape_rejects_unknown_duplicate_null_overflow_and_noninteger_input() {
    let original = std::str::from_utf8(CASES[1].1).unwrap();
    for (before, after) in [
        ("58000000", "5.8e7"),
        ("58000000", "58000000.0"),
        ("58000000", "-0"),
        ("58000000", "null"),
        (
            "\"selected_iuc\": 5",
            "\"selected_iuc\": 5, \"selected_iuc\": 5",
        ),
        ("\"selected_iuc\": 5", "\"x~/y\": 5"),
    ] {
        let failed = BasicOfdmaConfiguration::from_json(original.replace(before, after).as_bytes())
            .unwrap_err();
        if after.contains("x~") {
            assert_eq!(failed.pointer, "/simulation/x~0~1y");
        }
    }
    assert!(BasicOfdmaConfiguration::from_json(format!("{original}{{}}").as_bytes()).is_err());
    assert!(BasicOfdmaConfiguration::from_json(&[0xff]).is_err());
    for (path, value) in [
        ("/receiver", Value::Null),
        ("/simulation/source", json!({"type":"prbs15","seed":0})),
        ("/receiver", json!({"maximum_pilot_gap":64})),
    ] {
        let mut source = recipe(1);
        let (parent, key) = path.rsplit_once('/').unwrap();
        source.pointer_mut(parent).unwrap()[key] = value;
        assert!(build(&source).is_err());
    }
    let mut source = recipe(1);
    source["channel"]["excluded_bands"] = Value::Array(vec![json!({}); 64]);
    assert_eq!(
        build(&source).unwrap_err().category,
        ErrorCode::ResourceLimit
    );
}

#[test]
fn native_model_options_controls_and_assignment_preserve_independent_owners() {
    let mut source = recipe(1);
    source["simulation"]["source"] = json!({"type":"prbs15","seed":32767});
    source["simulation"]["selected_iuc"] = json!(13);
    source["channel"]["subcarrier_zero_hz"] = json!(54_300_000);
    source["receiver"] = json!({"channel_estimation":"frame_pilot_linear","maximum_pilot_gap":90,"ldpc_max_iterations":12});
    source["output"] = json!({"spectrum":false,"qam_constellation":false,"rxmer":false,"fec_report":false,"resource_grid":false});
    source["channel_model"] = json!({"type":"synthetic","parameters":ChannelConfig::default()});
    source["pre_equalization"] = json!({"mode":"synthetic","parameters":{"initial_id":1,"initial":null,"events":[],"probes":[]}});
    let basic = build(&source).unwrap();
    let doc = basic.document();
    assert_eq!(doc.simulation.source_seed, 32767);
    assert_eq!(doc.simulation.maximum_pilot_gap, 90);
    assert_eq!(doc.simulation.channel, Some(ChannelConfig::default()));
    assert!(doc.simulation.synthetic_pre_eq.is_some());
    assert_eq!(basic.options().retained_points, 0);
    assert_eq!(
        basic.receiver_observation_policy(),
        ReceiverObservationPolicy::default()
    );
    let view = inspection(&basic, 5);
    assert_eq!(view["assigned_iucs"], json!([13]));
    assert_eq!(view["origin_source"], "/channel/subcarrier_zero_hz");
    assert_eq!(
        view["field_origins"]["/simulation/channel"],
        "/channel_model/parameters"
    );
    source["channel_model"]["parameters"]["taps"][0]["invalid"] = json!(true);
    assert!(build(&source).is_err());
}

#[test]
fn partial_grants_invalid_families_and_holes_remain_distinct() {
    for (index, (_, _, _)) in CASES.iter().enumerate() {
        let mut source = recipe(index);
        let default = &mut source["iuc_profiles"][1];
        default["default_modulation"] = json!("zero");
        default["default_pilot_pattern"] = json!(0);
        assert!(build(&source).is_ok()); // Unscheduled zero-loaded IUC is inspectable.
        source["simulation"] = json!({"selected_iuc":13});
        assert_eq!(build(&source).unwrap_err().field, "grant.no_transmit");
        let mut source = recipe(index);
        source["iuc_profiles"][0]["frequency_overrides"][0]["pilot_pattern"] =
            json!(if index == 0 { 12 } else { 5 });
        assert_eq!(build(&source).unwrap_err().field, "profile.pilot_family");
        let mut source = recipe(index);
        source["channel"]["unused_bands"][0] = source["channel"]["excluded_bands"][0].clone();
        let error = build(&source).unwrap_err();
        assert_eq!(error.field, "geometry.band_overlap");
        assert_eq!(error.interval, Some([62_000_000, 62_800_000]));
    }
}
#[test]
fn generated_restore_accepts_reformatting_and_rejects_divergent_science() {
    let (_, source, canonical) = CASES[0];
    let basic = BasicOfdmaConfiguration::from_json(source).unwrap();
    let external = ConfigurationDocument::from_json(canonical).unwrap();
    let restored = basic
        .clone()
        .with_generated_document(external.clone())
        .unwrap();
    assert_eq!(restored.document().original_bytes(), Some(canonical));
    assert_eq!(restored.original_bytes(), source);
    let mut malformed = external;
    malformed.simulation.source_seed = 2;
    assert!(basic.clone().with_generated_document(malformed).is_err());
    let mut changed: Value = serde_json::from_slice(canonical).unwrap();
    changed["simulation"]["source_seed"] = json!(2);
    let different =
        ConfigurationDocument::from_json(&serde_json::to_vec(&changed).unwrap()).unwrap();
    assert!(basic.with_generated_document(different).is_err());
}

#[test]
fn editing_selection_changes_exactly_one_token_and_respects_explicit_assignment() {
    for (spacing, source, _) in CASES {
        let accepted = BasicOfdmaConfiguration::from_json(source).unwrap();
        let edit = accepted.with_selected_iuc(13).unwrap();
        let expected = std::str::from_utf8(source)
            .unwrap()
            .replace("\"selected_iuc\": 5", "\"selected_iuc\": 13");
        assert_eq!(edit.original_bytes(), expected.as_bytes());
        assert_eq!(accepted.original_bytes(), source);
        assert_eq!(
            edit.document().presets[0].assignment.assigned_iucs,
            if spacing == "25" {
                vec![5, 13]
            } else {
                vec![13]
            }
        );
        assert_eq!(
            accepted.with_selected_iuc(10).unwrap_err().field,
            "grant.unadvertised_iuc"
        );
    }
    let mut locked = recipe(1);
    locked["simulation"]["assigned_iucs"] = json!([5]);
    let accepted = build(&locked).unwrap();
    assert_eq!(
        accepted.with_selected_iuc(13).unwrap_err().field,
        "grant.unassigned_iuc"
    );
    assert_eq!(accepted.document().simulation.selected_iuc, 5);
}

#[test]
fn passive_basic_replacement_keeps_checked_candidate_separate() {
    for (_, source, _) in CASES {
        let original = BasicOfdmaConfiguration::from_json(source).unwrap();
        let mut accepted = Simulation::new(ExperimentOptions::default()).unwrap();
        accepted.configure_basic(original.clone()).unwrap();
        let replacement = original.with_selected_iuc(13).unwrap();
        let candidate = accepted.prepare_basic(replacement.clone()).unwrap();
        let plan = candidate.preview().unwrap();
        assert_eq!(candidate.basic_source().unwrap(), &replacement);
        assert_eq!(accepted.basic_source().unwrap(), &original);
        accepted.configure_basic(replacement).unwrap();
        assert_eq!(accepted.preview().unwrap(), plan);
    }
}

#[test]
fn planned_rate_uses_meaningful_bits_and_exact_emitted_samples() {
    // Independent mixed-modulation controls: six symbols/frame, two frames/grant,
    // one overlap tail/grant, no extra idle samples in either saved source.
    const SYMBOLS: usize = 12;
    const PREFIX: usize = 192;
    const TAIL: usize = 64;
    for (index, fft, source_bits) in [(0, 4096, 46_728), (1, 2048, 21_840)] {
        for grants in [1, 3] {
            let mut source = recipe(index);
            source["simulation"]["grants"] = json!(grants);
            let mut sim = Simulation::new(Default::default()).unwrap();
            sim.configure_basic(build(&source).unwrap()).unwrap();
            let plan = sim.preview().unwrap();
            let samples = ((fft + PREFIX) * SYMBOLS + TAIL) * grants;
            assert_eq!(plan.scheduled_samples, samples);
            assert_eq!(plan.source_bits, source_bits * grants);
            let expected = (source_bits * grants) as f64 / (samples as f64 / 102_400_000.0);
            assert!((plan.estimated_payload_bps().unwrap() - expected).abs() < 1e-6);
            let reference_coded = [53_032, 25_384][index] * grants;
            let gross = reference_coded as f64 / (samples as f64 / 102_400_000.0);
            assert!((plan.estimated_coded_bps().unwrap() - gross).abs() < 1e-6);
            assert_eq!(plan.estimated_schedule_bps(), plan.estimated_payload_bps());
            let mut delayed = plan.clone();
            const RECEIVER_DRAIN: usize = 16;
            delayed.received_samples += RECEIVER_DRAIN * grants;
            let elapsed = samples + (grants - 1) * RECEIVER_DRAIN;
            let elapsed_rate = (source_bits * grants) as f64 / (elapsed as f64 / 102_400_000.0);
            assert!((delayed.estimated_schedule_bps().unwrap() - elapsed_rate).abs() < 1e-6);
            // Admission with a real synthetic guard interval must use the complete TX support.
            let mut guarded = sim.configuration().unwrap().clone();
            guarded.guards.trailing = 32;
            let guarded = docsis_ofdma::simulation::preview(&guarded, sim.options()).unwrap();
            assert_eq!(guarded.scheduled_samples, samples + 32 * grants);
            let expected_guarded =
                (source_bits * grants) as f64 / ((samples + 32 * grants) as f64 / 102_400_000.0);
            assert!((guarded.estimated_payload_bps().unwrap() - expected_guarded).abs() < 1e-6);
            let mut empty = plan;
            empty.scheduled_samples = 0;
            empty.received_samples = 0;
            assert_eq!(empty.estimated_coded_bps(), None);
            assert_eq!(empty.estimated_schedule_bps(), None);
            assert_eq!(empty.estimated_payload_bps(), None);
        }
    }
}
