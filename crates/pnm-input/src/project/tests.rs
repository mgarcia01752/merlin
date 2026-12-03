/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Aggregate original-storage boundary without allocating oversized payloads.
use super::*;
use serde_json::json;

#[test]
fn cached_original_storage_admits_the_inclusive_boundary_and_rejects_sum_overflow() {
    let mut downstream = Project::from_bytes(include_bytes!(
        "../../../../examples/workbench/downstream/single/workbench.merlin.json"
    ))
    .unwrap();
    let upstream = Project::from_bytes(
        &serde_json::to_vec(&json!({
            // Independent schema-3 and disabled-observation transport anchors.
            "schema_version":3,"application":"MERLIN","direction":"upstream",
            "contents":{"input":{"kind":"configuration","document":include_str!(
                "../../../../examples/cli/upstream/us-50khz.json")},
            "options":docsis_ofdma::api::ExperimentOptions::default(),
            "receiver_observations":{"maximum_frames":0,"maximum_scalar_slots":0}}
        }))
        .unwrap(),
    )
    .unwrap();
    // Instrument only the cached admitted byte counter: the 96 MiB policy edge
    // and checked-add overflow must not require huge capture allocations in tests.
    let original_limit_bytes = 96 * 1024 * 1024;
    downstream.original_input_bytes = original_limit_bytes;
    assert_eq!(
        Project::collection_info(&[&downstream])
            .unwrap()
            .original_input_bytes,
        original_limit_bytes
    );
    assert_eq!(
        Project::collection_info(&[&downstream, &upstream])
            .err()
            .unwrap()
            .code(),
        ErrorCode::ResourceLimit
    );
    downstream.original_input_bytes = usize::MAX;
    assert_eq!(
        Project::collection_info(&[&downstream, &upstream])
            .err()
            .unwrap()
            .code(),
        ErrorCode::ResourceLimit
    );
}

#[test]
fn combined_native_admission_counts_both_original_owners_against_one_budget() {
    let downstream = Project::from_bytes(include_bytes!(
        "../../../../examples/workbench/downstream/single/workbench.merlin.json"
    ))
    .unwrap();
    let mut upstream = Project::from_bytes(include_bytes!("../../../../examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json")).unwrap();
    // Vary the validated original-storage counters at the collection boundary without allocating 96 MiB.
    upstream.original_input_bytes = MAX_TOTAL_ORIGINAL_BYTES - downstream.original_input_bytes;
    assert!(Project::collection_info(&[&downstream, &upstream]).is_ok());
    upstream.original_input_bytes += 1;
    assert!(CombinedProject::new(Arc::new(downstream), Arc::new(upstream)).is_err());
}

#[test]
fn directional_and_combined_analyzer_settings_roundtrip_with_original_inputs() {
    use docsis_ofdm_fec::api::{SpectrumSettings, SpectrumWindow, WindowParameters};
    let ds = Project::from_bytes(include_bytes!(
        "../../../../examples/workbench/downstream/single/workbench.merlin.json"
    ))
    .unwrap();
    let us = Project::from_bytes(include_bytes!(
        "../../../../examples/workbench/upstream/ideal-25khz/workbench.merlin.json"
    ))
    .unwrap();
    assert!(ds.spectrum_analyzer().is_default() && us.spectrum_analyzer().is_default());
    let names = [
        "hann",
        "hamming",
        "blackman",
        "rectangular",
        "blackman_harris",
        "flat_top",
        "nuttall",
        "kaiser",
    ];
    for (name, window) in names.into_iter().zip(SpectrumWindow::ALL) {
        let expected = SpectrumSettings {
            window,
            ..Default::default()
        }
        .validated()
        .unwrap();
        let wire = serde_json::to_value(expected).unwrap();
        assert_eq!(wire["window"], name);
        assert_eq!(
            serde_json::from_value::<SpectrumSettings>(wire).unwrap(),
            expected
        );
    }
    let kaiser = SpectrumSettings {
        window: SpectrumWindow::Kaiser,
        window_parameters: Some(WindowParameters { beta: 12. }),
        ..Default::default()
    };
    let flat = SpectrumSettings {
        window: SpectrumWindow::FlatTop,
        rbw_hz: 120_000,
        ..Default::default()
    };
    let from_ds: serde_json::Value = serde_json::from_slice(ds.original_document()).unwrap();
    let from_us: serde_json::Value = serde_json::from_slice(us.original_document()).unwrap();
    let ds = ds.with_spectrum_analyzer(kaiser).unwrap();
    let us = us.with_spectrum_analyzer(flat).unwrap();
    let after_us: serde_json::Value = serde_json::from_slice(us.original_document()).unwrap();
    assert_eq!(after_us["contents"]["input"], from_us["contents"]["input"]);
    let after_ds: serde_json::Value = serde_json::from_slice(ds.original_document()).unwrap();
    assert_eq!(after_ds["sections"], from_ds["sections"]);
    let wrapped = Project::from_bytes(ds.to_json().unwrap().as_bytes()).unwrap();
    assert_eq!(wrapped.spectrum_analyzer(), kaiser);
    assert_eq!(
        wrapped
            .with_spectrum_analyzer(flat)
            .unwrap()
            .spectrum_analyzer(),
        flat
    );
    let pair = CombinedProject::new(Arc::new(ds), Arc::new(us)).unwrap();
    let restored = CombinedProject::from_bytes(pair.to_json().unwrap().as_bytes()).unwrap();
    assert_eq!(
        restored
            .component(ProjectDirection::Downstream)
            .spectrum_analyzer(),
        kaiser
    );
    assert_eq!(
        restored
            .component(ProjectDirection::Upstream)
            .spectrum_analyzer(),
        flat
    );
    for invalid in [
        json!({"window":1}),
        json!({"window":"Hann"}),
        json!({"window":"unknown"}),
        json!({"rbw_hz":42}),
        json!({"window":"hann","window_parameters":{"beta":8.6}}),
        json!({"window":"kaiser","window_parameters":{"beta":33}}),
        json!({"window":"kaiser","window_parameters":{"other":1}}),
    ] {
        let mut bad = from_us.clone();
        bad["contents"]["spectrum_analyzer"] = invalid;
        assert!(Project::from_bytes(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
}
