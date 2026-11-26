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
    model.preview_rxmer_design(b"{}").unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert!(!model.error.message().is_empty());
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
