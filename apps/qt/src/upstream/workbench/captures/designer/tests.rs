/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Actual worker, original-source, cancellation, persistence and export acceptance.
use super::*;
use crate::shell::{ApplicationSessions, Direction};
use crate::upstream::workbench::tests::{configured, wait_for};
use std::sync::atomic::{AtomicU64, Ordering};

// Independent temporary-output identities, not scientific source IDs.
static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(1);

fn request(model: &mut Model) -> String {
    model.begin_draft("rxmerDesigner").unwrap();
    model.draft_state()["values"]["field/0"]
        .as_str()
        .unwrap()
        .into()
}

fn preview(model: &mut Model, input: &str) {
    model.preview_rxmer_design(input.as_bytes()).unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert!(model.error.message().is_empty(), "{}", model.state());
}

#[test]
fn actual_design_preview_preserves_science_and_has_shared_axes_without_plc() {
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = configured(application.clone());
    let key = model.key;
    let downstream = application.snapshot(Direction::Downstream);
    let upstream = application.snapshot(Direction::Upstream);
    let original = model
        .controller
        .as_ref()
        .unwrap()
        .inspect(|simulation| simulation.document().unwrap().to_json().unwrap())
        .unwrap();
    let request = request(&mut model);
    preview(&mut model, &request);
    assert_eq!(model.key, key);
    assert_eq!(application.snapshot(Direction::Downstream), downstream);
    assert_eq!(application.snapshot(Direction::Upstream), upstream);
    assert_eq!(
        model
            .controller
            .as_ref()
            .unwrap()
            .inspect(|simulation| simulation.document().unwrap().to_json().unwrap())
            .unwrap(),
        original
    );
    assert!(model.capture.is_none());
    let state = model.designer_state();
    assert_eq!(state["view"]["synthetic"], true);
    assert_eq!(state["view"]["request"], request);
    assert_eq!(state["view"]["plot"]["bands"], json!([]));
    let points = state["view"]["plot"]["points"].as_array().unwrap();
    assert_eq!(
        state["view"]["plot"]["comparison"]
            .as_array()
            .unwrap()
            .len(),
        points.len()
    );
    let source = &model.designer.as_ref().unwrap().value().source;
    let capture =
        merlin::upstream::inputs::RxmerCapture::from_pnm(&source.value().original).unwrap();
    for (point, reading) in points.iter().zip(capture.readings_db()) {
        assert_eq!(point["rxmer_db"], serde_json::to_value(reading).unwrap());
    }
}

#[test]
fn invalid_cancelled_and_stale_designs_keep_the_prior_preview_and_release_charges() {
    let application = ApplicationSessions::desktop().unwrap();
    let baseline_usage = application.budget().usage();
    let mut model = configured(application.clone());
    let request = request(&mut model);
    preview(&mut model, &request);
    let source = Arc::clone(&model.designer.as_ref().unwrap().value().source);
    let old_view = model.designer.as_ref().unwrap().value().view.clone();
    assert!(model.preview_rxmer_design(b"{}").is_err());
    assert_eq!(model.designer.as_ref().unwrap().value().view, old_view);
    model.preview_rxmer_design(request.as_bytes()).unwrap();
    model.cancel_rxmer_design();
    wait_for(|| model.poll()["preparing"] == false);
    assert!(Arc::ptr_eq(
        &model.designer.as_ref().unwrap().value().source,
        &source
    ));
    model.plot_rxmer_design(0, 4).unwrap();
    application.configure_upstream(true).unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert!(model
        .error
        .message()
        .contains("changed during capture inspection"));
    assert_eq!(model.designer.as_ref().unwrap().value().view, old_view);
    drop(source);
    drop(model);
    assert!(application.active().is_none());
    wait_for(|| application.budget().usage() == baseline_usage);
}

#[test]
fn actual_export_keeps_exact_pair_and_refuses_an_existing_directory() {
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = configured(application);
    let request = request(&mut model);
    preview(&mut model, &request);
    let ordinal = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "merlin-us-rxmer-design-{}-{ordinal}",
        std::process::id()
    ));
    let expected = SyntheticRxmerCapture::design_from_json(&request).unwrap();
    model.save_rxmer_design(directory.clone()).unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert!(model.error.message().is_empty(), "{}", model.state());
    assert_eq!(
        fs::read(directory.join(BINARY_NAME)).unwrap(),
        expected.capture().original_bytes()
    );
    assert_eq!(
        fs::read_to_string(directory.join(SIDECAR_NAME)).unwrap(),
        expected.to_json().unwrap()
    );
    model.save_rxmer_design(directory.clone()).unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert!(!model.error.message().is_empty());
    assert_eq!(
        fs::read(directory.join(BINARY_NAME)).unwrap(),
        expected.capture().original_bytes()
    );
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn actual_designer_apply_uses_the_correlated_public_configuration_and_runs() {
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(application.clone()).unwrap();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/workbench/upstream/ideal-50khz/workbench.merlin.json");
    let blank = application.snapshot(Direction::Upstream);
    model
        .open_project(path, blank, crate::shell::ReplacePermission::RequireClean)
        .unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert!(model.error.message().is_empty(), "{}", model.state());
    let accepted = model
        .controller
        .as_ref()
        .unwrap()
        .inspect(|simulation| {
            (
                simulation.options().clone(),
                simulation.receiver_observation_policy(),
            )
        })
        .unwrap();
    let downstream = application.snapshot(Direction::Downstream);
    let request = request(&mut model);
    let draft = model.draft_state();
    let old_key = model.key;
    model
        .apply_draft(
            "rxmerDesigner",
            draft["token"].as_str().unwrap(),
            &json!({"field/0":request}).to_string(),
        )
        .unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert!(model.error.message().is_empty(), "{}", model.state());
    assert_ne!(model.key, old_key);
    assert_eq!(model.draft_state()["outcome"], "accepted");
    assert_eq!(application.snapshot(Direction::Downstream), downstream);
    assert!(application.snapshot(Direction::Upstream).dirty);
    let after = model
        .controller
        .as_ref()
        .unwrap()
        .inspect(|simulation| {
            (
                simulation.options().clone(),
                simulation.receiver_observation_policy(),
            )
        })
        .unwrap();
    assert_eq!(after, accepted);
    assert!(model
        .controller
        .as_ref()
        .unwrap()
        .inspect(|simulation| simulation
            .document()
            .unwrap()
            .simulation
            .synthetic_rxmer
            .is_some())
        .unwrap());
    model.start().unwrap();
    wait_for(|| model.poll()["busy"] == false);
    assert!(model.report.is_some(), "{}", model.state());
    assert_eq!(
        model.report.as_ref().unwrap().1.value().status,
        merlin::upstream::RunStatus::Completed
    );
    let actual = model.report.as_ref().unwrap().1.value();
    assert!(actual.compared_source_bits > 0);
    assert_eq!(actual.bit_errors, 0);
    let expected = json!({"compared_source_bits":actual.compared_source_bits,"bit_errors":actual.bit_errors,"status":actual.status});
    let ordinal = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "merlin-us-designer-project-{}-{ordinal}",
        std::process::id()
    ));
    fs::create_dir(&directory).unwrap();
    let path = directory.join("workbench.merlin.json");
    model.save_project(Some(path.clone())).unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert!(model.error.message().is_empty(), "{}", model.state());
    let bytes = fs::read(path).unwrap();
    let mut headless = merlin::common::Project::from_bytes(&bytes)
        .unwrap()
        .upstream_simulation()
        .unwrap();
    let report = headless.run().unwrap();
    assert_eq!(
        json!({"compared_source_bits":report.compared_source_bits,"bit_errors":report.bit_errors,"status":report.status}),
        expected
    );
    if let Some(path) = std::env::var_os("MERLIN_RXMER_DESIGN_QT_SAVED") {
        let path = PathBuf::from(path);
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap()
            .write_all(&bytes)
            .unwrap();
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path.with_extension("reference.json"))
            .unwrap()
            .write_all(expected.to_string().as_bytes())
            .unwrap();
    }
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn blank_designer_uses_effective_channel_edges_and_keeps_interior_holes_on_their_grid() {
    // Independent UCD centers and indices. The narrow ideal fixtures schedule
    // only their first eight minislots but retain the rest as UCD unused carriers.
    let scenarios = [
        (
            "ideal-25khz/workbench.merlin.json",
            256,
            800,
            "6.400",
            "26.375",
        ),
        (
            "ideal-50khz/workbench.merlin.json",
            128,
            400,
            "6.400",
            "26.350",
        ),
        (
            "basic-mixed-50khz/workbench.merlin.json",
            74,
            480,
            "58.000",
            "81.950",
        ),
        (
            "full-width-iuc-performance/25khz/iuc-09.merlin.json",
            152,
            3792,
            "85.600",
            "180.375",
        ),
        (
            "full-width-iuc-performance/50khz/iuc-09.merlin.json",
            76,
            1896,
            "85.600",
            "180.350",
        ),
    ];
    for (project, first, count, lower, upper) in scenarios {
        let application = ApplicationSessions::desktop().unwrap();
        let mut model = Model::new(application.clone()).unwrap();
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/workbench/upstream")
            .join(project);
        model
            .open_project(
                path,
                application.snapshot(Direction::Upstream),
                crate::shell::ReplacePermission::RequireClean,
            )
            .unwrap();
        wait_for(|| model.poll()["preparing"] == false);
        let input = request(&mut model);
        assert_eq!(
            model.draft_state()["options"]["initial_grid_from_cmts"],
            true
        );
        let envelope: Value = serde_json::from_str(&input).unwrap();
        let wire = &envelope["request"];
        assert_eq!(wire["first_active_subcarrier"], first, "{project}");
        assert_eq!(wire["values"]["count"], count, "{project}");
        preview(&mut model, &input);
        let state = model.designer_state();
        let chart = &state["view"]["plot"];
        assert_eq!(chart["count"], count);
        assert_eq!(chart["x_ticks"][0]["label"], lower);
        assert_eq!(
            chart["x_ticks"].as_array().unwrap().last().unwrap()["label"],
            upper
        );
        let points = chart["points"].as_array().unwrap();
        assert_eq!(points[0]["physical_carrier"], first);
        assert_eq!(
            points.last().unwrap()["physical_carrier"],
            first + count - 1
        );
        assert!(points.last().unwrap()["rxmer_db"].is_number());
        if project.starts_with("basic-mixed") {
            // The excluded 62.000–62.750 MHz centers are holes. Unused
            // 72.800–73.550 MHz still belong to this configured input grid.
            assert_eq!(
                wire["values"]["missing_subcarriers"],
                json!((154..=169).collect::<Vec<_>>())
            );
            assert!(points[154 - first]["rxmer_db"].is_null());
            assert!(points[370 - first]["rxmer_db"].is_number());
            let mut readings = vec![json!(34.0); count];
            let mut samples = envelope.clone();
            samples["request"]["values"] = json!({"kind":"samples","readings_db":readings});
            assert!(model
                .preview_rxmer_design(samples.to_string().as_bytes())
                .is_err());
            readings[154 - first..=169 - first].fill(Value::Null);
            samples["request"]["values"]["readings_db"] = json!(readings);
            preview(&mut model, &samples.to_string());
        } else {
            assert_eq!(wire["values"]["missing_subcarriers"], json!([]));
        }
    }
}

#[test]
fn standalone_extent_is_editable_and_cmts_preview_and_apply_preserve_the_grid() {
    let application = ApplicationSessions::desktop().unwrap();
    let mut blank = Model::new(application.clone()).unwrap();
    let mut example: Value = serde_json::from_str(&request(&mut blank)).unwrap();
    example["request"]["first_active_subcarrier"] = 160.into();
    example["request"]["values"]["count"] = 4.into();
    example["request"]["values"]["missing_subcarriers"] = json!([161]);
    preview(&mut blank, &example.to_string());
    assert_eq!(blank.designer_state()["view"]["plot"]["count"], 4);
    drop(blank);

    let mut model = configured(application);
    let initial = request(&mut model);
    preview(&mut model, &initial);
    let basis: Value = serde_json::from_str(&initial).unwrap();
    let token = model.draft_state()["token"].as_str().unwrap().to_owned();
    for (path, replacement) in [
        ("/request/first_active_subcarrier", json!(160)),
        ("/request/subcarrier_spacing_khz", json!(25)),
        ("/request/subcarrier_zero_hz", json!(1)),
        ("/request/cm_mac", json!([1, 2, 3, 4, 5, 6])),
        ("/request/values/count", json!(4)),
        ("/request/values/missing_subcarriers", json!([161])),
        (
            "/request/values",
            json!({"kind":"samples","readings_db":[35.0]}),
        ),
    ] {
        let mut edit = basis.clone();
        *edit.pointer_mut(path).unwrap() = replacement;
        let changed = edit.to_string();
        assert!(
            model.preview_rxmer_design(changed.as_bytes()).is_err(),
            "{path}"
        );
        assert_eq!(model.designer_state()["view"]["request"], initial);
        model
            .apply_draft(
                "rxmerDesigner",
                &token,
                &json!({"field/0":changed}).to_string(),
            )
            .unwrap();
        wait_for(|| model.poll()["preparing"] == false);
        assert_eq!(model.draft_state()["outcome"], "rejected", "{path}");
    }
}

#[test]
fn measured_designer_uses_the_captured_ucd_tuning_over_the_original_generic_preset() {
    const MEASURED: &[u8] = include_bytes!(
        "../../../../../../../examples/measurements/upstream/measured/capture-driven.json"
    );
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(application).unwrap();
    model.apply(MEASURED).unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    let envelope: Value = serde_json::from_str(&request(&mut model)).unwrap();
    let wire = &envelope["request"];
    // Generic context declares zero Hz. The reassembled UCD and matching
    // wire RxMER capture supply 12.8 MHz independently of that context.
    assert_eq!(wire["subcarrier_zero_hz"], 12_800_000);
    assert_eq!(wire["first_active_subcarrier"], 128);
    assert_eq!(wire["values"]["count"], 400);
    let request = envelope.to_string();
    preview(&mut model, &request);
    let state = model.designer_state();
    let ticks = state["view"]["plot"]["x_ticks"].as_array().unwrap();
    assert_eq!(ticks.first().unwrap()["label"], "19.200");
    assert_eq!(ticks.last().unwrap()["label"], "39.150");
}

fn bound_fixture(kind: &str, first_db: f64) -> Value {
    const DESIGN: &str = include_str!(
        "../../../../../../../examples/measurements/upstream/rxmer/generated/design-us-50khz.json"
    );
    let mut input: Value = serde_json::from_str(DESIGN).unwrap();
    input["source"] =
        json!({"id":"9007199254740993","baseline_sha256":"ab".repeat(32),"kind":kind});
    input["recipe"] = json!({});
    input["request"]["subcarrier_zero_hz"] = json!(0);
    input["request"]["first_active_subcarrier"] = json!(128);
    input["request"]["values"] = json!({"kind":"samples","readings_db":[first_db,null,32.37]});
    input
}

fn source_export_directory() -> PathBuf {
    let ordinal = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "merlin-rxmer-bound-{}-{ordinal}",
        std::process::id()
    ))
}

#[test]
fn source_bound_native_preview_retains_fractional_values_nulls_and_projects_edits() {
    let application = ApplicationSessions::desktop().unwrap();
    let budget = application.budget();
    let initial_usage = budget.usage();
    let mut input = bound_fixture("synthetic", 34.13);
    {
        let (_, initial) = generate(input.to_string().as_bytes(), budget).unwrap();
        assert_eq!(initial["native_model_values"], true);
        assert_eq!(initial["plot"]["points"][0]["rxmer_db"], 34.13);
        assert_eq!(initial["plot"]["comparison"][0]["rxmer_db"], 34.13);
    }
    input["recipe"]["edits"] = json!([{"scope":{"mode":"all"},"first_hz":6_400_000,"last_hz":6_400_000,"value_db":31.5625}]);
    let (source, edited) = generate(input.to_string().as_bytes(), budget).unwrap();
    assert!(source.value().original.is_empty());
    assert_eq!(edited["plot"]["points"][0]["rxmer_db"], 31.5625);
    assert_eq!(edited["plot"]["comparison"][0]["rxmer_db"], 34.13);
    let panned = view(&source, 1, 2).unwrap();
    assert!(panned["plot"]["points"][0]["rxmer_db"].is_null());
    assert_eq!(panned["plot"]["points"][1]["physical_carrier"], 130);
    assert_eq!(panned["plot"]["points"][1]["rxmer_db"], 32.37);
    assert_eq!(panned["plot"]["frequency_label"], "Frequency (MHz)");
    let directory = source_export_directory();
    export(&source, &directory).unwrap();
    let wire = fs::read(directory.join(BINARY_NAME)).unwrap();
    let capture = merlin::upstream::inputs::RxmerCapture::from_pnm(&wire).unwrap();
    assert_eq!(capture.readings_db(), &[Some(31.5), None, Some(32.25)]);
    assert!(directory.join(SIDECAR_NAME).is_file());
    fs::remove_dir_all(directory).unwrap();
    drop(source);
    assert_eq!(budget.usage(), initial_usage);
}

#[test]
fn source_bound_native_values_outside_wire_range_remain_usable_until_export() {
    let application = ApplicationSessions::desktop().unwrap();
    let input = bound_fixture("synthetic", 71.125);
    let (source, accepted) = generate(input.to_string().as_bytes(), application.budget()).unwrap();
    assert_eq!(accepted["plot"]["points"][0]["rxmer_db"], 71.125);
    let directory = source_export_directory();
    let error = export(&source, &directory).unwrap_err();
    assert!(
        error.contains("cannot be exported as a CMTS PNM file"),
        "{error}"
    );
    assert!(!directory.exists());
    assert_eq!(
        view(&source, 0, 1).unwrap()["plot"]["points"][0]["rxmer_db"],
        71.125
    );
}

#[test]
fn source_bound_measured_preview_uses_the_actual_encoded_quarters() {
    let application = ApplicationSessions::desktop().unwrap();
    use sha2::{Digest, Sha256};
    let mut input = bound_fixture("measured", 34.25);
    let baseline = SyntheticRxmerCapture::from_json(&input["request"].to_string()).unwrap();
    let original = baseline.capture().original_bytes();
    input["source"]["baseline_sha256"] = format!("{:x}", Sha256::digest(original)).into();
    input["source"]["baseline_pnm"] = json!(original);
    input["request"]["values"]["readings_db"][2] = json!(32.25);
    input["recipe"]["edits"] = json!([{"scope":{"mode":"all"},"first_hz":6_400_000,"last_hz":6_400_000,"value_db":31.5625}]);
    let (source, accepted) = generate(input.to_string().as_bytes(), application.budget()).unwrap();
    assert_eq!(accepted["plot"]["comparison"][0]["rxmer_db"], 34.25);
    assert!(accepted["plot"]["summary"]
        .as_str()
        .unwrap()
        .contains("Loaded CMTS RxMER"));
    assert_eq!(accepted["plot"]["points"][0]["rxmer_db"], 31.5);
    assert!(accepted["plot"]["points"][1]["gap"].as_bool().unwrap());
    let binary =
        merlin::upstream::inputs::RxmerCapture::from_pnm(&source.value().original).unwrap();
    assert_eq!(binary.readings_db(), &[Some(31.5), None, Some(32.25)]);
}
