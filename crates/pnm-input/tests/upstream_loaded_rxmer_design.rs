/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! End-to-end individual-source replay with exact archival identity and native precision.
use docsis_ofdma::api::ConfigurationDocument;
use pnm_input::{
    project::Project,
    upstream::{MeasuredExperiment, RxmerCapture, SyntheticRxmerCapture},
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const SYNTHETIC: &[u8] =
    include_bytes!("../../../examples/cli/upstream/us-synthetic-playback.json");
const MEASURED_50: &str =
    include_str!("../../../examples/measurements/upstream/measured/capture-driven.json");
const FULL_25: &[u8] = include_bytes!(
    "../../../examples/workbench/upstream/full-width-iuc-performance/25khz/iuc-09.merlin.json"
);
const FULL_50: &[u8] = include_bytes!(
    "../../../examples/workbench/upstream/full-width-iuc-performance/50khz/iuc-09.merlin.json"
);

fn parsed(input: &str) -> Value {
    serde_json::from_str(input).unwrap()
}

#[test]
fn measured_derivative_reopens_in_both_numerologies_and_preserves_all_original_bytes() {
    for fixture in [FULL_25, FULL_50] {
        let mut wb: Value = serde_json::from_slice(fixture).unwrap();
        let original = wb["contents"]["input"]["document"]
            .as_str()
            .unwrap()
            .to_owned();
        let plan = MeasuredExperiment::from_json(original.as_bytes()).unwrap();
        let source = &plan.rxmer[0];
        let baseline = RxmerCapture::from_pnm(&source.bytes).unwrap();
        let raw = baseline.raw_readings();
        let id = source.id;
        let mut editor = parsed(&plan.rxmer_source_design(id).unwrap());
        assert_eq!(editor["source"]["id"], id.to_string());
        assert_eq!(editor["source"]["kind"], "measured");
        assert_eq!(
            editor["source"]["baseline_sha256"],
            baseline.original_sha256()
        );
        assert_eq!(
            editor["request"]["values"]["readings_db"],
            json!(baseline.readings_db())
        );
        let first = usize::from(baseline.header().first_active_subcarrier);
        let center = first + baseline.readings_db().len() / 2;
        let center_hz = u64::from(baseline.header().subcarrier_zero_hz)
            + center as u64 * u64::from(baseline.header().subcarrier_spacing_khz) * 1000;
        editor["recipe"]["edits"] = json!([{"scope":{"mode":"all"},"first_hz":center_hz,"last_hz":center_hz,"value_db":37.13}]);
        let edit = editor.to_string();
        let preview = SyntheticRxmerCapture::source_design_readings(&edit).unwrap();
        assert_eq!(preview[center - first], Some(37.25));
        let derived = plan.with_rxmer_source_design(id, &edit).unwrap();
        let saved = derived.to_json().unwrap();
        let wrapper = parsed(&saved);
        assert_eq!(wrapper["original_document"], original);
        assert_eq!(wrapper["rxmer_edits"].as_array().unwrap().len(), 1);
        assert_eq!(derived.rxmer[0].bytes, source.bytes);
        assert_eq!(wrapper["rxmer_edits"][0]["readings"][center - first], 149);
        let expected = raw
            .iter()
            .enumerate()
            .map(|(index, octet)| if index == center - first { 149 } else { *octet })
            .collect::<Vec<_>>();
        assert_eq!(wrapper["rxmer_edits"][0]["readings"], json!(expected));
        let mut expected_file = source.bytes.clone();
        let header_len = expected_file.len() - raw.len();
        expected_file[header_len + center - first] = 149;
        assert_eq!(
            wrapper["rxmer_edits"][0]["derived_sha256"],
            format!("{:x}", Sha256::digest(expected_file))
        );
        wb["contents"]["input"]["document"] = json!(saved);
        let project = Project::from_bytes(&serde_json::to_vec(&wb).unwrap()).unwrap();
        let session = project.upstream_simulation().unwrap();
        let actual = session.configured_rxmer(Some(0), 0).unwrap().unwrap();
        assert_eq!(actual.readings_db[center], Some(37.25));
        assert_eq!(actual.readings_db[first], baseline.readings_db()[0]);
        let reopened = MeasuredExperiment::from_json(saved.as_bytes()).unwrap();
        assert!(reopened.with_rxmer_source_design(id, &edit).is_err());
        let opened = parsed(&reopened.rxmer_source_design(id).unwrap());
        assert_eq!(
            opened["request"]["values"]["readings_db"][center - first],
            37.25
        );
        let unchanged = reopened
            .with_rxmer_source_design(id, &opened.to_string())
            .unwrap();
        assert_eq!(unchanged.original_bytes().unwrap(), saved.as_bytes());
        let provenance = parsed(&unchanged.provenance_json().unwrap());
        assert_eq!(
            provenance["original_plan_bytes"],
            json!(original.as_bytes())
        );
        assert_eq!(provenance["derived_rxmer_edits"], wrapper["rxmer_edits"]);
        let mut restored = opened;
        restored["request"]["values"]["readings_db"][center - first] =
            json!(baseline.readings_db()[center - first]);
        let restored = reopened
            .with_rxmer_source_design(id, &restored.to_string())
            .unwrap();
        assert_eq!(restored.original_bytes().unwrap(), original.as_bytes());
    }
}

#[test]
fn measured_multisource_edits_reject_foreign_stale_tampered_or_recursive_inputs() {
    let mut base = parsed(MEASURED_50);
    let mut second = base["rxmer"][0].clone();
    second["id"] = json!(u64::MAX);
    base["rxmer"].as_array_mut().unwrap().push(second);
    base["rxmer_policy"] = json!("interpolate");
    base["rxmer_offsets"] = json!([0, 6]);
    let original = base.to_string();
    let plan = MeasuredExperiment::from_json(original.as_bytes()).unwrap();
    let a = plan.rxmer[0].id;
    let mut first = parsed(&plan.rxmer_source_design(a).unwrap());
    first["request"]["values"]["readings_db"][0] = json!(33.5);
    assert!(plan
        .with_rxmer_source_design(u64::MAX, &first.to_string())
        .is_err());
    let once = plan
        .with_rxmer_source_design(a, &first.to_string())
        .unwrap();
    let mut second = parsed(&once.rxmer_source_design(u64::MAX).unwrap());
    assert_eq!(second["source"]["id"], u64::MAX.to_string());
    second["request"]["values"]["readings_db"][0] = json!(45.25);
    let twice = once
        .with_rxmer_source_design(u64::MAX, &second.to_string())
        .unwrap();
    let saved = parsed(&twice.to_json().unwrap());
    let persisted = MeasuredExperiment::from_json(saved.to_string().as_bytes()).unwrap();
    assert_eq!(persisted.rxmer, plan.rxmer);
    assert_eq!(persisted.rxmer_offsets, Some(vec![0, 6]));
    assert_eq!(persisted.rxmer_policy, "interpolate");
    assert_eq!(saved["rxmer_edits"].as_array().unwrap().len(), 2);
    let config = persisted.prepare().unwrap().0;
    assert_eq!(
        config.rxmer.unwrap().at(3).unwrap().contributors,
        [(a, 0.5), (u64::MAX, 0.5)]
    );
    for (pointer, bad) in [
        ("/rxmer_edits/0/derived_sha256", json!("bad")),
        ("/rxmer_edits/0/original_sha256", json!("bad")),
        ("/rxmer_edits/0/source_id", json!(u64::MAX)),
        ("/rxmer_edits/0/source_id", json!(0)),
        ("/rxmer_edits/1/readings", json!([])),
        ("/original_document", json!(saved.to_string())),
        ("/schema_version", json!(2)),
    ] {
        let mut broken = saved.clone();
        *broken.pointer_mut(pointer).unwrap() = bad;
        assert!(
            MeasuredExperiment::from_json(broken.to_string().as_bytes()).is_err(),
            "{pointer}"
        );
    }
    let mut externally_changed = persisted.clone();
    externally_changed
        .association
        .adapter_evidence
        .push_str(" changed after admission");
    assert!(externally_changed.to_json().is_err());

    let mut wrong = parsed(&persisted.rxmer_source_design(a).unwrap());
    wrong["request"]["values"]["readings_db"][0] = Value::Null;
    assert!(persisted
        .with_rxmer_source_design(a, &wrong.to_string())
        .is_err());
    let mut wrong = parsed(&persisted.rxmer_source_design(a).unwrap());
    wrong["request"]["capture_time_epoch_seconds"] = json!(1);
    assert!(persisted
        .with_rxmer_source_design(a, &wrong.to_string())
        .is_err());
}

#[test]
fn synthetic_edit_preserves_native_precision_and_every_other_selection_field() {
    let mut source: Value = serde_json::from_slice(SYNTHETIC).unwrap();
    let refs = &mut source["simulation"]["synthetic_rxmer"]["sources"];
    refs[1]["id"] = json!(u64::MAX);
    refs[1]["mer_db"][128] = json!(45.123456789);
    refs[1]["mer_db"][129] = json!(72.375);
    let wire = source.to_string();
    let doc = ConfigurationDocument::from_json(wire.as_bytes()).unwrap();
    let source = doc.simulation.synthetic_rxmer.as_ref().unwrap();
    let mut draft =
        parsed(&SyntheticRxmerCapture::configuration_source_design(&doc, u64::MAX).unwrap());
    assert_eq!(draft["source"]["kind"], "synthetic");
    assert_eq!(draft["source"]["id"], u64::MAX.to_string());
    assert_eq!(
        draft["request"]["values"]["readings_db"],
        json!(source.sources[1].mer_db)
    );
    assert!(draft["request"]["values"]["readings_db"][0].is_null());
    draft["request"]["values"]["readings_db"][130] = json!(36.12345);
    let design = draft.to_string();
    let preview = SyntheticRxmerCapture::source_design_readings(&design).unwrap();
    assert_eq!(preview[128], Some(45.123456789));
    assert_eq!(preview[129], Some(72.375));
    let edited =
        SyntheticRxmerCapture::apply_to_configuration_source(&doc, u64::MAX, &design).unwrap();
    let actual = edited.simulation.synthetic_rxmer.as_ref().unwrap();
    assert_eq!(actual.policy, source.policy);
    assert_eq!(actual.offsets, source.offsets);
    assert_eq!(actual.sources[0], source.sources[0]);
    assert_eq!(actual.sources[1].id, u64::MAX);
    assert_eq!(actual.sources[1].mer_db, preview);
    assert_eq!(edited.original_bytes(), Some(wire.as_bytes()));
    assert!(
        SyntheticRxmerCapture::apply_to_configuration_source(&edited, u64::MAX, &design).is_err()
    );
    let reopened =
        parsed(&SyntheticRxmerCapture::configuration_source_design(&edited, u64::MAX).unwrap());
    assert_eq!(reopened["request"]["values"]["readings_db"][130], 36.12345);
    let mut illegal = reopened;
    illegal["request"]["first_active_subcarrier"] = 1.into();
    assert!(SyntheticRxmerCapture::apply_to_configuration_source(
        &edited,
        u64::MAX,
        &illegal.to_string()
    )
    .is_err());
}

#[test]
fn measured_edits_export_the_exact_admitted_wire_header_for_opaque_ccap_identities() {
    // Independent CCAP-OSSI Table 410 byte positions, including all 256 CCAP-ID
    // octets. A nonzero admitted minor and padding distinguish a preserved header
    // from a reconstruction using a UTF-8 label.
    const MINOR_OFFSET: usize = 5;
    const ID_START: usize = 14;
    const ID_BYTES: usize = 256;
    let mut example = parsed(MEASURED_50);
    let original: Vec<u8> = serde_json::from_value(example["rxmer"][0]["bytes"].clone()).unwrap();
    let id = example["rxmer"][0]["id"].as_u64().unwrap();
    for (prefix, display) in [(&[0xfe, 0x80][..], ""), (&b"Q"[..], "Q"), (&[][..], "")] {
        let mut bytes = original.clone();
        let mut raw_id = [0; ID_BYTES];
        raw_id[..prefix.len()].copy_from_slice(prefix);
        raw_id[ID_BYTES - 1] = 0xa7;
        bytes[ID_START..ID_START + ID_BYTES].copy_from_slice(&raw_id);
        bytes[MINOR_OFFSET] = 7;
        example["rxmer"][0]["bytes"] = json!(bytes);
        example["association"]["ccap_id_raw"] = json!(raw_id.as_slice());
        let plan = MeasuredExperiment::from_json(example.to_string().as_bytes()).unwrap();
        let mut design = parsed(&plan.rxmer_source_design(id).unwrap());
        assert_eq!(design["request"]["ccap_id"], display);
        assert_eq!(design["source"]["baseline_pnm"], json!(bytes));
        let unchanged = SyntheticRxmerCapture::design_from_json(&design.to_string()).unwrap();
        assert_eq!(unchanged.capture().original_bytes(), bytes);
        assert_eq!(unchanged.capture().header().ccap_id_raw, raw_id);
        design["request"]["values"]["readings_db"][0] = json!(27.13);
        let staged = design.to_string();
        let preview = SyntheticRxmerCapture::source_design_readings(&staged).unwrap();
        let export = SyntheticRxmerCapture::design_from_json(&staged).unwrap();
        assert_eq!(export.capture().readings_db(), preview);
        let mut expected = bytes.clone();
        let data_start = expected.len() - preview.len();
        expected[data_start] = 109; // 27.25 dB after wire quantization.
        assert_eq!(export.capture().original_bytes(), expected);
        let sidecar = parsed(&export.to_json().unwrap());
        assert_eq!(sidecar["origin"], "derived_measured_rxmer");
        assert_eq!(sidecar["measurement_performed"], false);
        assert_eq!(sidecar["header"]["minor_version"], 7);
        assert_eq!(sidecar["header"]["ccap_id_raw"], json!(raw_id.as_slice()));
        let applied = plan.with_rxmer_source_design(id, &staged).unwrap();
        assert_eq!(applied.rxmer[0].bytes, bytes);
        let reopened =
            MeasuredExperiment::from_json(applied.to_json().unwrap().as_bytes()).unwrap();
        let rebased = parsed(&reopened.rxmer_source_design(id).unwrap());
        assert_eq!(rebased["source"]["baseline_pnm"], json!(expected));
        assert_eq!(rebased["request"]["ccap_id"], display);
        let mut foreign_header = design.clone();
        foreign_header["source"]["baseline_pnm"][MINOR_OFFSET] = json!(8);
        let bad = foreign_header.to_string();
        assert!(SyntheticRxmerCapture::design_from_json(&bad).is_err());
        assert!(SyntheticRxmerCapture::source_design_readings(&bad).is_err());
        assert!(plan.with_rxmer_source_design(id, &bad).is_err());
        let mut changed_identity = design.clone();
        changed_identity["request"]["ccap_id"] = json!("unrelated");
        assert!(SyntheticRxmerCapture::design_from_json(&changed_identity.to_string()).is_err());
    }
}

#[test]
fn loaded_random_variation_replays_from_capture_preserving_nulls_and_source_bytes() {
    for fixture in [FULL_25, FULL_50] {
        let wb: Value = serde_json::from_slice(fixture).unwrap();
        let original = wb["contents"]["input"]["document"].as_str().unwrap();
        let plan = MeasuredExperiment::from_json(original.as_bytes()).unwrap();
        let source = &plan.rxmer[0];
        let mut edit = parsed(&plan.rxmer_source_design(source.id).unwrap());
        let preview = |edit: &Value| {
            SyntheticRxmerCapture::source_design_readings(&edit.to_string()).unwrap()
        };
        let baseline = preview(&edit);
        edit["recipe"]["random_variation"] = json!({"standard_deviation_db":1.5,"seed":41});
        let varied = preview(&edit);
        assert_ne!(varied, baseline);
        assert_eq!(varied, preview(&edit));
        assert!(varied
            .iter()
            .zip(&baseline)
            .all(|(v, b)| v.is_none() == b.is_none()));
        let applied = plan
            .with_rxmer_source_design(source.id, &edit.to_string())
            .unwrap();
        let reopened =
            MeasuredExperiment::from_json(applied.to_json().unwrap().as_bytes()).unwrap();
        assert_eq!(reopened.rxmer[0].bytes, source.bytes);
        assert_eq!(
            preview(&parsed(&reopened.rxmer_source_design(source.id).unwrap())),
            varied
        );
        edit["recipe"]["random_variation"]["seed"] = json!(42);
        assert_ne!(preview(&edit), varied);
        edit["recipe"]["random_variation"]["standard_deviation_db"] = json!(0);
        assert_eq!(preview(&edit), baseline);
    }
}
