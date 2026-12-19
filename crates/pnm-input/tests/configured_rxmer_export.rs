/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Export admitted sources and compare every physical reading independently of the encoder.
use docsis_ofdma::api::ConfigurationDocument;
use pnm_input::upstream::{ConfiguredRxmerExport, MeasuredExperiment, RxmerCapture};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, sync::atomic::AtomicBool};

const MASTER_25: &str = include_str!(
    "../../../examples/workbench/upstream/full-width-iuc-performance/25khz/master.merlin.json"
);
const MASTER_50: &str = include_str!(
    "../../../examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json"
);
const CAPTURE_DRIVEN: &str =
    include_str!("../../../examples/measurements/upstream/measured/capture-driven.json");
const SYNTHETIC: &str = include_str!("../../../examples/cli/upstream/us-synthetic-playback.json");
const DIGEST_25: &str = "bed2e5408479b8a26b5d10376e5797c7f0b128fcc96b32a635f3fdb18e171d5b";
const DIGEST_50: &str = "a30b66a4d6fa812c07e3b661f68dfc64e50290016adedb8b9a9ee5b76fff68a4";

fn parsed(input: &str) -> Value {
    serde_json::from_str(input).unwrap()
}

fn master(wb: &str) -> MeasuredExperiment {
    let project = parsed(wb);
    MeasuredExperiment::from_json(
        project["contents"]["input"]["document"]
            .as_str()
            .unwrap()
            .as_bytes(),
    )
    .unwrap()
}

#[test]
fn both_masters_preserve_wire_identity_and_every_physical_coordinate_after_iuc_and_reopen() {
    for (fixture, spacing, first, count, hash) in [
        (MASTER_25, 25_000, 152, 3792, DIGEST_25),
        (MASTER_50, 50_000, 76, 1896, DIGEST_50),
    ] {
        let plan = master(fixture);
        let selected = &plan.rxmer[0];
        let baseline = RxmerCapture::from_pnm(&selected.bytes).unwrap();
        let reselected = plan.with_synthetic_transmit_iuc(13).unwrap();
        let reopened =
            MeasuredExperiment::from_json(reselected.to_json().unwrap().as_bytes()).unwrap();
        for source in [&plan, &reselected, &reopened] {
            let export = ConfiguredRxmerExport::from_measured(source, selected.id).unwrap();
            assert_eq!(export.binary(), selected.bytes);
            assert_eq!(format!("{:x}", Sha256::digest(export.binary())), hash);
            let capture = RxmerCapture::from_pnm(export.binary()).unwrap();
            assert_eq!(capture.header(), baseline.header());
            let sidecar = parsed(export.sidecar());
            assert_eq!(sidecar["origin"], "synthetic");
            assert_eq!(sidecar["active_input_sha256"], hash);
            assert_eq!(sidecar["binary_sha256"], hash);
            assert_eq!(sidecar["original_sha256"], hash);
            assert_eq!(sidecar["carrier_count"], count);
            assert_eq!(sidecar["conversion"]["rounded"], 0);
            assert_eq!(sidecar["conversion"]["clipped"], 0);
            assert_eq!(sidecar["header"]["first_active_subcarrier"], first);
            assert_eq!(sidecar["spacing_hz"], spacing);
            assert_eq!(
                sidecar["adapter_evidence"],
                source.association.adapter_evidence
            );
            let zero = sidecar["header"]["subcarrier_zero_hz"].as_u64().unwrap();
            assert_eq!(zero + first * spacing, 85_600_000);
            for (offset, raw) in baseline.raw_readings().iter().enumerate() {
                assert_eq!(capture.raw_readings()[offset], *raw);
                assert_eq!(sidecar["raw_readings"][offset], *raw);
                assert_eq!(
                    sidecar["requested_readings_db"][offset],
                    json!(baseline.readings_db()[offset])
                );
                assert_eq!(
                    sidecar["readings_db"][offset],
                    json!(capture.readings_db()[offset])
                );
                assert_eq!(
                    zero + (first + offset as u64) * spacing,
                    85_600_000 + offset as u64 * spacing
                );
            }
        }
    }
}

#[test]
fn applied_edit_retains_missing_bins_header_and_other_source_after_reopen() {
    let mut inputs = parsed(CAPTURE_DRIVEN);
    let bytes = inputs["rxmer"][0]["bytes"].as_array_mut().unwrap();
    // Last carrier in this fixture's PNM extent is in the admitted unused band.
    *bytes.last_mut().unwrap() = json!(255);
    let mut other = inputs["rxmer"][0].clone();
    other["id"] = json!(2);
    inputs["rxmer"].as_array_mut().unwrap().push(other);
    inputs["rxmer_policy"] = json!("interpolate");
    inputs["rxmer_offsets"] = json!([0, 6]);
    let plan = MeasuredExperiment::from_json(inputs.to_string().as_bytes()).unwrap();
    let original = &plan.rxmer[0];
    let baseline = RxmerCapture::from_pnm(&original.bytes).unwrap();
    let mut design = parsed(&plan.rxmer_source_design(original.id).unwrap());
    design["request"]["values"]["readings_db"][0] = json!(37.13);
    let edited = plan
        .with_rxmer_source_design(original.id, &design.to_string())
        .unwrap();
    let reopened = MeasuredExperiment::from_json(edited.to_json().unwrap().as_bytes()).unwrap();
    let export = ConfiguredRxmerExport::from_measured(&reopened, original.id).unwrap();
    let mut expected = original.bytes.clone();
    let first_octet = expected.len() - baseline.raw_readings().len();
    expected[first_octet] = 149; // 37.13 dB is admitted at 37.25 dB.
    assert_eq!(export.binary(), expected);
    let sidecar = parsed(export.sidecar());
    assert_eq!(sidecar["original_sha256"], baseline.original_sha256());
    assert_eq!(
        sidecar["binary_sha256"],
        format!("{:x}", Sha256::digest(&expected))
    );
    assert_eq!(sidecar["source_kind"], "derived_pnm");
    assert_eq!(sidecar["origin"], "unspecified");
    assert_eq!(sidecar["conversion"]["missing"], 1);
    assert_eq!(
        sidecar["readings_db"].as_array().unwrap().last().unwrap(),
        &Value::Null
    );
    assert_eq!(reopened.rxmer[0].bytes, original.bytes);
    assert_eq!(
        ConfiguredRxmerExport::from_measured(&reopened, 2)
            .unwrap()
            .binary(),
        original.bytes
    );
    assert!(ConfiguredRxmerExport::from_measured(&reopened, 3).is_err());
}

#[test]
fn native_source_rounds_once_preserves_full_grid_and_rejects_out_of_range_readings() {
    let mut value = parsed(SYNTHETIC);
    let first_carrier = 128;
    value["simulation"]["synthetic_rxmer"]["sources"][1]["mer_db"][first_carrier] = json!(35.125);
    let config = ConfigurationDocument::from_json(value.to_string().as_bytes()).unwrap();
    let source = &config.simulation.synthetic_rxmer.as_ref().unwrap().sources[1];
    let export = ConfiguredRxmerExport::from_configuration(&config, source.id).unwrap();
    let decoded = RxmerCapture::from_pnm(export.binary()).unwrap();
    let sidecar = parsed(export.sidecar());
    assert_eq!(decoded.raw_readings().len(), source.mer_db.len());
    assert_eq!(decoded.raw_readings()[first_carrier], 141);
    assert_eq!(decoded.readings_db()[0], None);
    assert_eq!(sidecar["requested_readings_db"], json!(source.mer_db));
    assert_eq!(sidecar["readings_db"][first_carrier], 35.25);
    assert!(sidecar["conversion"]["rounded"].as_u64().unwrap() >= 1);
    assert_eq!(
        sidecar["metadata_origin"],
        "merlin_synthetic_model_defaults"
    );
    assert!(sidecar["original_sha256"].is_null());
    value["simulation"]["synthetic_rxmer"]["sources"][1]["mer_db"][first_carrier] = json!(64.0);
    let out_of_range = ConfigurationDocument::from_json(value.to_string().as_bytes()).unwrap();
    assert!(ConfiguredRxmerExport::from_configuration(&out_of_range, source.id).is_err());
}

#[test]
fn single_file_pair_is_complete_or_preserves_existing_destinations() {
    let plan = master(MASTER_50);
    let export = ConfiguredRxmerExport::from_measured(&plan, plan.rxmer[0].id).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let binary = temp.path().join("accepted.bin");
    let sidecar = temp.path().join("accepted.bin.merlin.json");
    let run = AtomicBool::new(false);
    assert_eq!(
        export
            .save(&binary, &AtomicBool::new(true))
            .unwrap_err()
            .code,
        "cancelled"
    );
    assert!(!binary.exists() && !sidecar.exists());
    assert!(export
        .save(&temp.path().join("missing/accepted.bin"), &run)
        .is_err());
    fs::write(&binary, b"existing binary").unwrap();
    assert!(export.save(&binary, &run).is_err());
    assert!(!sidecar.exists());
    assert_eq!(fs::read(&binary).unwrap(), b"existing binary");
    fs::remove_file(&binary).unwrap();
    fs::write(&sidecar, b"existing sidecar").unwrap();
    assert!(export.save(&binary, &run).is_err());
    assert!(!binary.exists());
    assert_eq!(fs::read(&sidecar).unwrap(), b"existing sidecar");
    fs::remove_file(&sidecar).unwrap();
    export.save(&binary, &run).unwrap();
    assert_eq!(fs::read_to_string(sidecar).unwrap(), export.sidecar());
    assert_eq!(fs::read(binary).unwrap(), export.binary());
    assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 2);
}

#[test]
fn admitted_vendor_header_survives_without_synthetic_identity_normalization() {
    let mut input = parsed(CAPTURE_DRIVEN);
    let original: Vec<u8> = serde_json::from_value(input["rxmer"][0]["bytes"].clone()).unwrap();
    let mut ccap = RxmerCapture::from_pnm(&original)
        .unwrap()
        .header()
        .ccap_id_raw
        .clone();
    // Independent header fixture: 4-byte signature, 2 version bytes and two u32 fields.
    const CCAP_ID_START: usize = 4 + 2 + 2 * 4;
    const MAJOR_MINOR_INDEX: usize = 5;
    ccap[0] = b'C'; // Preserve case and opaque bytes following the terminator.
    *ccap.last_mut().unwrap() = 0xa5; // Nonzero padding remains part of the binary identity.
    let mut bytes = original;
    bytes[MAJOR_MINOR_INDEX] = 19; // Accepted vendor minor version.
    bytes[CCAP_ID_START..CCAP_ID_START + ccap.len()].copy_from_slice(&ccap);
    input["rxmer"][0]["bytes"] = json!(bytes);
    input["association"]["ccap_id_raw"] = json!(ccap);
    let plan = MeasuredExperiment::from_json(input.to_string().as_bytes()).unwrap();
    let export = ConfiguredRxmerExport::from_measured(&plan, plan.rxmer[0].id).unwrap();
    assert_eq!(export.binary(), bytes);
    let metadata = parsed(export.sidecar());
    assert_eq!(metadata["ccap_id_text"], "Ccap.example");
    assert_eq!(metadata["header"]["ccap_id_raw"], json!(ccap));
    assert_eq!(metadata["header"]["minor_version"], 19);
}
