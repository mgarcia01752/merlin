/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! File identity and atomic admission using real decoder inputs with independently varied fields.
use docsis_ofdm_fec::api::NamedCapture;
use pnm_input::{
    admission::{associate, MeasurementInput, MeasurementKind},
    project::{Project, ProjectDirection},
    upstream::{PreEqCapture, RxmerCapture},
};
use serde_json::Value;
use ProjectDirection::{Downstream, Upstream};
const DS_RX: &[u8] = include_bytes!("../../../examples/workbench/downstream/single/rxmer.bin");
const DS_RESPONSE: &[u8] =
    include_bytes!("../../../examples/workbench/downstream/single/ds-channel-estimate.bin");
const DS_PROFILE: &[u8] =
    include_bytes!("../../../examples/workbench/downstream/single/modulation-profile.bin");
const MEASURED: &[u8] =
    include_bytes!("../../../examples/measurements/upstream/measured/capture-driven.json");
const TOLERANCE: u32 = 90_000;
fn input(bytes: &[u8], direction: ProjectDirection) -> MeasurementInput {
    MeasurementInput::decode(
        NamedCapture::new("測定 file.wrong-extension", bytes.into()).unwrap(),
        direction,
    )
    .unwrap()
}
fn admit(inputs: &mut Vec<MeasurementInput>, next: MeasurementInput) -> Result<(), String> {
    associate(inputs, &next, TOLERANCE, TOLERANCE).map_err(|e| e.field.to_owned())?;
    inputs.push(next);
    Ok(())
}
fn measured() -> Value {
    serde_json::from_slice(MEASURED).unwrap()
}
fn bytes(v: &Value) -> Vec<u8> {
    serde_json::from_value(v.clone()).unwrap()
}
#[test]
fn compatible_ds_files_in_reverse_order_retain_originals_and_multiple_epochs() {
    for order in [
        [DS_PROFILE, DS_RESPONSE, DS_RX],
        [DS_RX, DS_RESPONSE, DS_PROFILE],
    ] {
        let mut accepted = Vec::new();
        for source in order {
            admit(&mut accepted, input(source, Downstream)).unwrap();
        }
        let mut later = DS_RX.to_vec();
        later[9] += 1;
        admit(&mut accepted, input(&later, Downstream)).unwrap();
        assert_eq!(accepted.len(), 4);
        assert_eq!(accepted[3].delivery.bytes(), later);
        assert_eq!(accepted[0].delivery.bytes(), order[0]);
        assert_eq!(
            admit(&mut accepted, input(&later, Downstream)).unwrap_err(),
            "sha256"
        );
    }
}
#[test]
fn incompatible_ds_inputs_report_exact_fields_and_preserve_the_baseline() {
    let data: Value = serde_json::from_slice(include_bytes!(
        "../../../examples/measurements/downstream/channel-widths/90mhz/rxmer.json"
    ))
    .unwrap();
    let original = serde_json::to_vec(&data).unwrap();
    for (field, replacement, diagnostic) in [
        ("mac_address", Value::from("02:00:00:00:AA:FF"), "cm_mac"),
        ("channel_id", Value::from(229), "channel_id"),
        (
            "subcarrier_spacing",
            Value::from(50_000),
            "subcarrier_spacing_hz",
        ),
        (
            "subcarrier_zero_frequency",
            Value::from(10_000),
            "subcarrier_zero_hz",
        ),
        (
            "first_active_subcarrier_index",
            Value::from(1),
            "first_physical_carrier",
        ),
    ] {
        let mut accepted = vec![input(&original, Downstream)];
        let mut changed = data.clone();
        changed[field] = replacement;
        let next = input(&serde_json::to_vec(&changed).unwrap(), Downstream);
        let issue = associate(&accepted, &next, TOLERANCE, TOLERANCE).unwrap_err();
        assert_eq!(issue.field, diagnostic);
        if diagnostic == "cm_mac" {
            assert_eq!(issue.incoming.as_deref(), Some("02:00:00:00:AA:FF"));
        }
        assert_ne!(issue.incoming, issue.accepted);
        assert_eq!(admit(&mut accepted, next).unwrap_err(), diagnostic);
        assert_eq!(accepted.len(), 1);
        assert_eq!(accepted[0].delivery.bytes(), original);
    }
    let mut shortened = data.clone();
    shortened["values"].as_array_mut().unwrap().pop();
    shortened["data_length"] = Value::from(shortened["values"].as_array().unwrap().len());
    assert_eq!(
        admit(
            &mut vec![input(&original, Downstream)],
            input(&serde_json::to_vec(&shortened).unwrap(), Downstream)
        )
        .unwrap_err(),
        "carrier_count"
    );
}
#[test]
fn wrong_direction_truncation_non_capture_and_saved_projects_never_initialize() {
    for (data, direction) in [
        (DS_RX, Upstream),
        (&DS_RX[..12], Downstream),
        (b"unrecognized".as_slice(), Downstream),
        (br#"{"application":"MERLIN","schema_version":3}"#, Upstream),
    ] {
        assert!(MeasurementInput::decode(
            NamedCapture::new("rxmer.bin", data.into()).unwrap(),
            direction
        )
        .is_err());
    }
}
#[test]
fn upstream_raw_bank_snapshots_remain_separate_from_applied_updates() {
    let plan = measured();
    let base = bytes(&plan["pre_eq_initial"]["bytes"]);
    let update = bytes(&plan["pre_eq_events"][0]["source"]["bytes"]);
    let mut inputs = Vec::new();
    assert_eq!(
        admit(&mut inputs, input(&update, Upstream)).unwrap_err(),
        "pre_eq_initial"
    );
    assert!(inputs.is_empty());
    admit(&mut inputs, input(&base, Upstream)).unwrap();
    assert_eq!(
        admit(&mut inputs, input(&update, Upstream)).unwrap_err(),
        "pre_eq.probe"
    );
    let mut early = update.clone();
    early[6..10].copy_from_slice(&base[6..10]);
    assert_eq!(
        admit(&mut inputs, input(&early, Upstream)).unwrap_err(),
        "capture_time"
    );
    let source = PreEqCapture::from_pnm(&base)
        .unwrap()
        .to_source_json()
        .unwrap();
    assert_eq!(
        admit(&mut inputs, input(source.as_bytes(), Upstream)).unwrap_err(),
        "sha256"
    );
    let mut snapshot = base.clone();
    snapshot[9] += 1;
    admit(&mut inputs, input(&snapshot, Upstream)).unwrap();
    assert_eq!(inputs[1].kind, MeasurementKind::AppliedBank);
    assert!(inputs[1].plan.is_none());
}
#[test]
fn incompatible_upstream_device_channel_and_rf_origin_preserve_accepted_bank() {
    let plan = measured();
    let base = bytes(&plan["pre_eq_initial"]["bytes"]);
    for (offset, field) in [
        (10, "channel_id"),
        (16, "cm_mac"),
        (22, "cmts_mac"),
        (26, "subcarrier_zero_hz"),
    ] {
        let mut other = base.clone();
        other[offset] ^= 1;
        let mut inputs = vec![input(&base, Upstream)];
        assert_eq!(
            admit(&mut inputs, input(&other, Upstream)).unwrap_err(),
            field
        );
        assert_eq!(inputs.len(), 1);
        assert_eq!(inputs[0].delivery.bytes(), base);
    }
}
#[test]
fn source_envelope_persists_with_original_hash_and_no_fabricated_configuration() {
    let plan = measured();
    let raw = bytes(&plan["rxmer"][0]["bytes"]);
    let envelope = RxmerCapture::from_pnm(&raw)
        .unwrap()
        .to_source_json()
        .unwrap();
    let m = input(envelope.as_bytes(), Upstream);
    let original_hash = m.sha256.clone();
    let project = Project::from_measurements(None, &[m]).unwrap();
    let saved = project.to_json().unwrap();
    let reopened = Project::from_bytes(saved.as_bytes()).unwrap();
    assert!(reopened.upstream_simulation().is_err());
    let files = reopened.measurements().unwrap();
    assert_eq!(files[0].delivery.bytes(), envelope.as_bytes());
    assert_eq!(files[0].sha256, original_hash);
    assert_eq!(
        admit(&mut files.clone(), input(&raw, Upstream)).unwrap_err(),
        "sha256"
    );
}
#[test]
fn explicit_replay_requires_the_exact_initial_bank_and_valid_probe() {
    let plan = measured();
    let base = bytes(&plan["pre_eq_initial"]["bytes"]);
    let update = bytes(&plan["pre_eq_events"][0]["source"]["bytes"]);
    assert_eq!(
        admit(&mut Vec::new(), input(MEASURED, Upstream)).unwrap_err(),
        "pre_eq_initial"
    );
    let mut wrong = base.clone();
    *wrong.last_mut().unwrap() ^= 1;
    assert_eq!(
        admit(
            &mut vec![input(&wrong, Upstream)],
            input(MEASURED, Upstream)
        )
        .unwrap_err(),
        "pre_eq_initial.sha256"
    );
    let mut inputs = vec![input(&base, Upstream)];
    admit(&mut inputs, input(MEASURED, Upstream)).unwrap();
    admit(&mut inputs, input(&update, Upstream)).unwrap();
    let mut foreign = update.clone();
    *foreign.last_mut().unwrap() ^= 1;
    assert!(admit(&mut inputs, input(&foreign, Upstream)).is_err());
    let mut bad = plan;
    bad["pre_eq_events"][0]["probe"] = 999.into();
    assert!(MeasurementInput::decode(
        NamedCapture::new("bad", serde_json::to_vec(&bad).unwrap()).unwrap(),
        Upstream
    )
    .is_err());
}

#[test]
fn raw_ucd_associates_without_a_modem_or_timestamp_but_rejects_a_different_rf_origin() {
    let plan = measured();
    let ucd = input(&bytes(&plan["ucd_fragments"][0]["bytes"]), Upstream);
    assert!(ucd.epoch.is_none());
    let bank = bytes(&plan["pre_eq_initial"]["bytes"]);
    associate(std::slice::from_ref(&ucd), &input(&bank, Upstream), 0, 0).unwrap();
    let mut shifted = bank;
    const LOW_CARRIER_ZERO_OCTET: usize = 26;
    shifted[LOW_CARRIER_ZERO_OCTET] ^= 1;
    let issue = associate(&[ucd], &input(&shifted, Upstream), 0, 0).unwrap_err();
    assert_eq!(issue.field, "subcarrier_zero_hz");
    assert_ne!(issue.incoming, issue.accepted);
}

#[test]
fn reopen_checks_integrity_and_configuration_even_if_an_incompatible_file_has_a_valid_hash() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use sha2::{Digest, Sha256};
    let plan = measured();
    let raw = bytes(&plan["pre_eq_initial"]["bytes"]);
    let member = input(&raw, Upstream);
    let passive = Project::from_measurements(None, &[member]).unwrap();
    let mut saved: Value = serde_json::from_slice(passive.original_document()).unwrap();
    let mut modified = raw.clone();
    const MODEM_ADDRESS_LAST_OCTET: usize = 16;
    modified[MODEM_ADDRESS_LAST_OCTET] ^= 1;
    let mut foreign = saved["contents"]["originals"][0].clone();
    foreign["base64"] = STANDARD.encode(&modified).into();
    saved["contents"]["originals"]
        .as_array_mut()
        .unwrap()
        .push(foreign);
    let stale_hash = Project::from_bytes(&serde_json::to_vec(&saved).unwrap())
        .err()
        .unwrap();
    assert!(stale_hash.to_string().contains("SHA-256"));
    saved["contents"]["originals"][1]["sha256"] = format!("{:x}", Sha256::digest(&modified)).into();
    let incompatible = Project::from_bytes(&serde_json::to_vec(&saved).unwrap())
        .err()
        .unwrap();
    assert!(incompatible.to_string().contains("cm_mac"));
    assert_eq!(passive.measurements().unwrap()[0].delivery.bytes(), raw);
}

#[test]
fn outside_downstream_time_tolerance_and_ambiguous_duplicate_epoch_have_distinct_diagnostics() {
    let mut baseline = vec![input(DS_RX, Downstream)];
    let mut changed = DS_RX.to_vec();
    *changed.last_mut().unwrap() ^= 1;
    let ambiguous = associate(&baseline, &input(&changed, Downstream), 0, 0).unwrap_err();
    assert_eq!(ambiguous.category, "Ambiguous capture");
    assert_eq!(ambiguous.field, "capture_time");
    let mut later = DS_RESPONSE.to_vec();
    const CAPTURE_SECONDS: std::ops::Range<usize> = 6..10;
    later[CAPTURE_SECONDS].copy_from_slice(&0u32.to_be_bytes());
    assert_eq!(
        admit(&mut baseline, input(&later, Downstream)).unwrap_err(),
        "capture_time"
    );
    assert_eq!(baseline.len(), 1);
}

#[test]
fn fft_overrun_and_unsupported_numerology_reject_even_the_first_downstream_capture() {
    let data: Value = serde_json::from_slice(include_bytes!(
        "../../../examples/measurements/downstream/channel-widths/90mhz/rxmer.json"
    ))
    .unwrap();
    for (field, value, expected) in [
        ("first_active_subcarrier_index", 8191, "fft_bin_coverage"),
        ("subcarrier_spacing", 37500, "subcarrier_spacing_hz"),
    ] {
        let mut changed = data.clone();
        changed[field] = value.into();
        let input =
            NamedCapture::new("observation.json", serde_json::to_vec(&changed).unwrap()).unwrap();
        assert_eq!(
            MeasurementInput::decode(input, Downstream)
                .unwrap_err()
                .1
                .field,
            expected
        );
    }
}
