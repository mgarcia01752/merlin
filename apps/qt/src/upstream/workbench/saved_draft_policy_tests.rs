/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Shipped saved-project overrides survive editing, execution and native file transactions.
use super::*;
use crate::upstream::workbench::observation_policy;
use merlin::upstream::{ExperimentOptions, ReceiverObservationPolicy};

// Independent (point capacity, selected tap count) oracles from the shipped ideal-50khz project.
const SAVED_RETENTION: (usize, usize) = (12_288, 6);
const EMBEDDED_RETENTION: (usize, usize) = (4_096, 2);

fn ideal_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/workbench/upstream/ideal-50khz/workbench.merlin.json")
}

fn open_idle(path: &Path) -> (ApplicationSessions, Box<Model>) {
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(application.clone()).unwrap();
    model
        .open_project(
            path.to_owned(),
            application.snapshot(Direction::Upstream),
            ReplacePermission::RequireClean,
        )
        .unwrap();
    drain(&mut model);
    assert_eq!(model.project_state()["status"], "opened");
    assert!(application.active().is_none());
    assert!(model.report.is_none());
    (application, model)
}

fn edit(model: &mut Model, section: &str, field: &str, value: String) {
    model.begin_draft(section).unwrap();
    let draft = model.draft_state();
    let key = draft["options"]["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["field"] == field)
        .unwrap()["key"]
        .as_str()
        .unwrap();
    let changes = serde_json::json!({key: value});
    model
        .apply_draft(
            section,
            draft["token"].as_str().unwrap(),
            &changes.to_string(),
        )
        .unwrap();
    drain(model);
}

fn assert_settings(
    model: &Model,
    document: &ConfigurationDocument,
    options: &ExperimentOptions,
    observations: ReceiverObservationPolicy,
) {
    model
        .controller
        .as_ref()
        .unwrap()
        .inspect(|actual| {
            assert_eq!(actual.options(), options);
            assert_eq!(actual.receiver_observation_policy(), observations);
            assert_eq!(actual.document().unwrap(), document);
        })
        .unwrap();
}

#[test]
fn ordinary_apply_preserves_saved_overrides_through_run_save_and_open() {
    let path = ideal_fixture();
    let source_bytes = std::fs::read(&path).unwrap();
    let original = Project::from_bytes(&source_bytes)
        .unwrap()
        .upstream_simulation()
        .unwrap();
    let mut expected = original.document().unwrap().clone();
    let options = original.options();
    let observations = original.receiver_observation_policy();
    assert_eq!(
        (options.retained_points, options.retained_taps.len()),
        SAVED_RETENTION
    );
    assert_eq!(
        (
            expected.simulation.retained_points,
            expected.simulation.retained_taps.len()
        ),
        EMBEDDED_RETENTION,
    );
    assert_ne!(observations, observation_policy::instruments().unwrap());

    // A different valid PRBS source must take effect in the running scientific configuration.
    expected.simulation.source_seed += 1;
    let (application, mut model) = open_idle(&path);
    edit(
        &mut model,
        "source",
        "source_seed",
        expected.simulation.source_seed.to_string(),
    );
    assert_eq!(
        model.draft_state()["outcome"],
        "accepted",
        "{}",
        model.state()
    );
    assert!(application.snapshot(Direction::Upstream).dirty);
    assert!(application.active().is_none());
    assert!(model.report.is_none());
    assert_settings(&model, &expected, options, observations);

    model.start().unwrap();
    let deadline = Instant::now() + WATCHDOG;
    while model.poll()["busy"] == true {
        assert!(Instant::now() < deadline, "{}", model.state());
        std::thread::sleep(POLL_INTERVAL);
    }
    let report = model.report.as_ref().unwrap().1.value();
    assert_eq!(report.status, RunStatus::Completed);
    assert_eq!(
        report.configuration.source_seed,
        expected.simulation.source_seed
    );
    assert_eq!(&report.options, options);
    assert!(report.reference_recovered && report.compared_source_bits > 0);
    assert_eq!(report.bit_errors, 0);

    let directory = Directory::new();
    let target = directory.0.join("edited.merlin.json");
    model.save_project(Some(target.clone())).unwrap();
    drain(&mut model);
    assert_eq!(model.project_state()["status"], "saved");
    let (_, reopened) = open_idle(&target);
    assert_settings(&reopened, &expected, options, observations);
    assert_eq!(std::fs::read(path).unwrap(), source_bytes);
}

#[test]
fn grant_edit_exceeding_effective_saved_sample_budget_preserves_accepted_session() {
    let bytes = std::fs::read(ideal_fixture()).unwrap();
    let original = Project::from_bytes(&bytes)
        .unwrap()
        .upstream_simulation()
        .unwrap();
    // Constrain the saved override to admit precisely the original grant;
    // its embedded document still admits a longer transmission.
    let mut expected_options = original.options().clone();
    expected_options.maximum_samples = original.preview().unwrap().received_samples;
    let mut wire: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    wire["contents"]["options"]["maximum_samples"] = expected_options.maximum_samples.into();
    let directory = Directory::new();
    let target = directory.0.join("limited.merlin.json");
    std::fs::write(&target, serde_json::to_vec(&wire).unwrap()).unwrap();

    let (application, mut model) = open_idle(&target);
    let accepted = application.snapshot(Direction::Upstream);
    let document = original.document().unwrap();
    let extra_frame = document.simulation.frames + 1;
    edit(&mut model, "grants", "frames", extra_frame.to_string());
    assert_eq!(
        model.draft_state()["outcome"],
        "rejected",
        "{}",
        model.state()
    );
    assert!(model.state()["error"]
        .as_str()
        .unwrap()
        .contains("experiment.samples"));
    assert_eq!(application.snapshot(Direction::Upstream), accepted);
    assert!(application.active().is_none());
    assert!(model.report.is_none());
    assert_settings(
        &model,
        document,
        &expected_options,
        original.receiver_observation_policy(),
    );
}
