// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Real, sanitized C-plane commands and PNM reports, independent of the transmitter.
use docsis_ofdma::api::{ApiError, Iq};
use pnm_input::{project::Project, upstream::MeasuredExperiment};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const JULY: &[u8] = include_bytes!(
    "../../../examples/workbench/upstream/pre-eq-multipart-ranging/workbench.merlin.json"
);
const NOVEMBER: &[u8] = include_bytes!(
    "../../../examples/workbench/upstream/pre-eq-packed-snapshots/workbench.merlin.json"
);
const REPORTED: &[u8] = include_bytes!(
    "../../../examples/workbench/upstream/pre-eq-multipart-ranging/reported-applied.bin"
);
const ADJUST: &[u8] = include_bytes!(
    "../../../examples/workbench/upstream/pre-eq-multipart-ranging/reported-last-update.bin"
);
const PARTIAL: &[u8] = include_bytes!(
    "../../../examples/workbench/upstream/pre-eq-packed-snapshots/inspection-last-update.bin"
);
const FIRST: usize = 74;
const END: usize = 1974;
const HEADER: usize = 34;

fn document(bytes: &[u8]) -> Value {
    let wrapper: Value = serde_json::from_slice(bytes).unwrap();
    serde_json::from_str(wrapper["contents"]["input"]["document"].as_str().unwrap()).unwrap()
}
fn admit(value: &Value) -> Result<MeasuredExperiment, ApiError> {
    MeasuredExperiment::from_json(&serde_json::to_vec(value).unwrap())
}
fn bytes(source: &Value) -> Vec<u8> {
    serde_json::from_value(source.clone()).unwrap()
}
fn pairs(data: &[u8], scale: f64) -> Vec<Iq> {
    data[HEADER..]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| Iq {
            re: f64::from(i16::from_be_bytes([b[0], b[1]])) / scale,
            im: f64::from(i16::from_be_bytes([b[2], b[3]])) / scale,
        })
        .collect()
}
fn reject(d: &Value, id: u64, expected: &str) {
    assert!(
        matches!(admit(d), Err(ApiError::SourceAssociation{source_id,field}) if source_id==id && field==expected),
        "expected {expected}, got {:?}",
        admit(d).err()
    );
}
fn change_group(d: &mut Value, event: usize, edit: impl FnOnce(&mut Value)) {
    let source = &mut d["pre_eq_events"][event]["source"]["bytes"];
    let mut group: Value = serde_json::from_slice(&bytes(source)).unwrap();
    edit(&mut group);
    *source = json!(serde_json::to_vec(&group).unwrap());
}
#[test]
fn july_set_adjust_match_independent_reported_words_and_source_gain() {
    let (config, _) = admit(&document(JULY)).unwrap().prepare().unwrap();
    let playback = config.pre_eq_updates.unwrap();
    let set = playback.at(1).unwrap().raw_coefficients();
    let product = playback.at(2).unwrap().raw_coefficients();
    let reported = pairs(REPORTED, 8192.0);
    let update = pairs(ADJUST, 16384.0);
    // Independent exported per-bin integer tables in ascending physical-bin order.
    let mut set_words = Sha256::new();
    for coefficient in &set[FIRST..END] {
        for component in [coefficient.re, coefficient.im] {
            set_words.update(((component * 16384.0) as i16).to_be_bytes());
        }
    }
    assert_eq!(
        format!("{:x}", set_words.finalize()),
        "38278722cc0270a371f8e8ccfab782d9ad61c95cca3736b885abe6f6552189d3"
    );
    assert_eq!(
        format!("{:x}", Sha256::digest(&ADJUST[HEADER..])),
        "eacaa3940f941519c4aa5932b3258a543068aa71b888ee90ade96c545b8dff8f"
    );
    let mut cross = 0.0;
    let mut energy = 0.0;
    for (index, bin) in (FIRST..END).enumerate() {
        let a = set[bin];
        let b = update[index];
        assert_eq!(
            product[bin],
            Iq {
                re: a.re * b.re - a.im * b.im,
                im: a.re * b.im + a.im * b.re
            }
        );
        cross += product[bin].re * reported[index].re + product[bin].im * reported[index].im;
        energy += product[bin].power();
    }
    let gain = cross / energy;
    let residual = ((FIRST..END)
        .zip(&reported)
        .map(|(bin, y)| {
            (y.re - gain * product[bin].re).powi(2) + (y.im - gain * product[bin].im).powi(2)
        })
        .sum::<f64>()
        / reported.iter().map(|v| v.power()).sum::<f64>())
    .sqrt();
    assert!((gain - 39.2716933253).abs() < 1e-8);
    assert!((residual - 0.000243690655).abs() < 1e-10);
    assert_eq!(
        playback.activations().collect::<Vec<_>>(),
        [(0, 1), (1, 2), (2, 3)]
    );
}
#[test]
fn six_snapshot_roundtrip_matches_all_true_bins_and_only_one_change() {
    let project = Project::from_bytes(NOVEMBER).unwrap();
    let saved = project.to_json().unwrap();
    let reopened = Project::from_bytes(saved.as_bytes()).unwrap();
    let plan = document(reopened.original_document());
    assert_eq!(plan, document(NOVEMBER));
    let (config, _) = admit(&plan).unwrap().prepare().unwrap();
    let playback = config.pre_eq_updates.unwrap();
    let bins: Vec<usize> = serde_json::from_value(plan["packed_applied_bins"].clone()).unwrap();
    assert_eq!(
        (bins.len(), bins[47], bins[48], bins.last()),
        (1867, 121, 123, Some(&1973))
    );
    for (symbol, id) in playback.activations() {
        let source = if symbol == 0 {
            &plan["pre_eq_initial"]
        } else {
            &plan["pre_eq_events"][symbol - 1]["source"]
        };
        let bank = playback.at(symbol).unwrap();
        assert_eq!(bank.generation(), id);
        assert_eq!(id as usize, symbol + 1);
        assert_eq!(bank.raw_coefficients()[122], Iq::default());
        for (&bin, expected) in bins.iter().zip(pairs(&bytes(&source["bytes"]), 8192.0)) {
            assert_eq!(bank.raw_coefficients()[bin], expected);
        }
        if symbol > 0 {
            assert_eq!(
                bank.coefficients() == playback.at(symbol - 1).unwrap().coefficients(),
                symbol != 1
            );
        }
    }
}
#[test]
fn november_last_update_is_contiguous_and_cannot_drive_a_complete_update() {
    let mut d = document(NOVEMBER);
    let updates = pairs(PARTIAL, 16384.0);
    let bins: Vec<usize> = serde_json::from_value(d["packed_applied_bins"].clone()).unwrap();
    let old = pairs(&bytes(&d["pre_eq_initial"]["bytes"]), 8192.0);
    let new = pairs(&bytes(&d["pre_eq_events"][0]["source"]["bytes"]), 8192.0);
    let common: Vec<_> = bins
        .iter()
        .enumerate()
        .filter_map(|(i, &bin)| updates.get(bin - FIRST).map(|u| (old[i] * *u, new[i])))
        .collect();
    assert_eq!(common.len(), 1834);
    let gain = common
        .iter()
        .map(|(a, b)| a.re * b.re + a.im * b.im)
        .sum::<f64>()
        / common.iter().map(|(a, _)| a.power()).sum::<f64>();
    let residual = (common
        .iter()
        .map(|(a, b)| (a.re * gain - b.re).powi(2) + (a.im * gain - b.im).powi(2))
        .sum::<f64>()
        / common.iter().map(|(_, b)| b.power()).sum::<f64>())
    .sqrt();
    assert!((residual - 0.000228475297).abs() < 1e-10);
    let first = &mut d["pre_eq_events"][0];
    first["source"]["bytes"] = json!(PARTIAL);
    first["operation"] = json!("adjust");
    first["base_bank"] = json!(1);
    first["probe"] = json!(1);
    d["probes"] = json!([{"id":1,"bank_id":1,"epoch_seconds":100,"symbol":0}]);
    reject(&d, 2, "pre_eq.last_update_incomplete_coverage");
}
#[test]
fn conflicting_identities_geometry_activation_lineage_and_source_time_reject() {
    for (offset, field) in [
        (16, "pre_eq.cm_mac"),
        (22, "pre_eq.cmts_mac"),
        (10, "pre_eq.upstream_channel_id"),
        (26, "pre_eq.subcarrier_zero_hz"),
        (29, "pre_eq.subcarrier_spacing_khz"),
    ] {
        let mut d = document(NOVEMBER);
        d["pre_eq_events"][0]["source"]["bytes"][offset] =
            json!(if offset == 29 { 25 } else { 42 });
        reject(&d, 2, field);
    }
    let mut d = document(NOVEMBER);
    d["packed_applied_bins"][48] = json!(122);
    reject(&d, 1, "pre_eq.packed_bin_map");
    let mut d = document(NOVEMBER);
    d["pre_eq_events"][1]["symbol"] = json!(1);
    reject(&d, 3, "pre_eq.activation_symbol");
    let mut d = document(NOVEMBER);
    for (i, v) in 699u32.to_be_bytes().iter().enumerate() {
        d["pre_eq_events"][1]["source"]["bytes"][6 + i] = json!(v);
    }
    reject(&d, 3, "measured.event_time_order");
    for (i, v) in 700u32.to_be_bytes().iter().enumerate() {
        d["pre_eq_events"][1]["source"]["bytes"][6 + i] = json!(v);
    }
    admit(&d).unwrap();
    let mut d = document(JULY);
    d["pre_eq_events"][1]["base_bank"] = json!(1);
    assert!(admit(&d).is_err());
    let mut d = document(JULY);
    d["pre_eq_events"][1]["application_status"] = json!(1);
    reject(&d, 3, "measured.event_status_or_identity");
}
#[test]
fn multipart_retransmission_coverage_and_address_admission() {
    let mut d = document(JULY);
    change_group(&mut d, 0, |g| {
        let p = g["parts"].as_array_mut().unwrap();
        let mut repeat = p[0].clone();
        repeat["packet"] = json!(3);
        p.insert(1, repeat);
    });
    let original = admit(&document(JULY)).unwrap().prepare().unwrap().0;
    assert_eq!(
        admit(&d).unwrap().prepare().unwrap().0.pre_eq_updates,
        original.pre_eq_updates
    );
    change_group(&mut d, 0, |g| g["parts"][1]["message"][100] = json!(42));
    reject(&d, 2, "ranging.conflicting_retransmission");
    for (index, field) in [
        (0, "ranging.cm_mac"),
        (6, "ranging.cmts_mac"),
        (21, "ranging.sid"),
        (22, "ranging.upstream_channel_id"),
        (12, "ranging.management_header"),
    ] {
        let mut d = document(JULY);
        change_group(&mut d, 0, |g| g["parts"][1]["message"][index] = json!(42));
        reject(&d, 2, field);
    }
    let mut d = document(JULY);
    change_group(&mut d, 0, |g| {
        g["parts"].as_array_mut().unwrap().pop();
    });
    reject(&d, 2, "ranging.missing_part");
    let mut d = document(JULY);
    change_group(&mut d, 1, |g| g["parts"][2]["transaction"] = json!(1));
    reject(&d, 3, "ranging.transaction_sequence");
    let mut d = document(JULY);
    change_group(&mut d, 0, |g| {
        // Part two has only the equalizer TLV. Shift both inclusive endpoints down one.
        let msg = &mut g["parts"][1]["message"];
        let packed = ((439u32 << 12) | 810).to_be_bytes();
        for (i, v) in packed[1..].iter().enumerate() {
            msg[26 + i] = json!(v);
        }
    });
    reject(&d, 2, "ranging.bin_overlap_or_exclusion");
}

#[test]
fn replaying_a_transaction_or_relabelling_its_packets_rejects() {
    let mut plan = document(JULY);
    change_group(&mut plan, 1, |group| {
        group["transaction"] = json!(1);
        for part in group["parts"].as_array_mut().unwrap() {
            part["transaction"] = json!(1);
        }
    });
    reject(&plan, 3, "ranging.repeated_transaction");
    let mut plan = document(JULY);
    change_group(&mut plan, 1, |group| group["parts"][0]["packet"] = json!(2));
    reject(&plan, 3, "ranging.transaction_sequence");
}

#[test]
fn correction_view_tracks_source_and_applied_banks_and_original_rf_gaps() {
    use pnm_input::upstream::{
        analyze_pre_eq,
        CorrectionPlane::{Applied, Input},
        PreEqMetric::*,
    };
    for (project, bank_count) in [(NOVEMBER, 6), (JULY, 3)] {
        let session = Project::from_bytes(project)
            .unwrap()
            .upstream_simulation()
            .unwrap();
        for symbol in 0..bank_count {
            let amplitude = analyze_pre_eq(&session, symbol, Applied, Magnitude).unwrap();
            let gd = analyze_pre_eq(&session, symbol, Applied, GroupDelay).unwrap();
            assert_eq!(gd.activations.len(), bank_count);
            assert_eq!(gd.selected, symbol);
            assert_eq!(gd.frequencies_hz.as_ref().unwrap()[FIRST], 108_500_000);
            assert!(gd.readings[FIRST..END]
                .iter()
                .flatten()
                .all(|v| v.is_finite()));
            let defined = gd.readings.iter().flatten().count();
            if bank_count == 6 {
                assert_eq!(amplitude.readings.iter().flatten().count(), 1867);
                assert!(defined <= 1867 && defined > 1800);
                assert!(amplitude
                    .readings
                    .iter()
                    .zip(&gd.readings)
                    .all(|(m, d)| m.is_some() || d.is_none()));
            } else if symbol == 0 {
                assert_eq!(defined, END - FIRST);
                assert!(gd.readings.iter().flatten().all(|v| *v == 0.0));
            } else if symbol == 2 {
                assert_eq!(gd.activations[symbol].base_bank, Some(2));
                assert!(gd.activations[symbol].probe.is_some());
                let input = analyze_pre_eq(&session, symbol, Input, Real).unwrap();
                let factors = pairs(ADJUST, 16384.0);
                assert_eq!(input.readings[FIRST], Some(factors[0].re));
                assert_ne!(
                    input.readings,
                    analyze_pre_eq(&session, symbol, Applied, Real)
                        .unwrap()
                        .readings
                );
            }
        }
        assert!(analyze_pre_eq(&session, usize::MAX, Applied, GroupDelay).is_err());
    }
}
