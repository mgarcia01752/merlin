/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Shipped saved-project overrides survive editing, execution and native file transactions.
use super::*;
use crate::upstream::workbench::observation_policy;
use merlin::upstream::{ExperimentOptions, ReceiverObservationPolicy};
use serde_json::{json, Value};

// Independent (point capacity, selected tap count) oracles from the shipped ideal-50khz project.
// Shipped 30 kHz analyzer budget, independent of the embedded input override.
const SAVED_RETENTION: (usize, usize) = (36_864, 6);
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

#[test]
fn basic_load_advanced_edit_save_and_reopen_use_the_schema_four_owner() {
    let bytes = include_bytes!(
        "../../../../../docs/development/features/simplified-ofdma/vectors/mixed-25khz.json"
    );
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(application.clone()).unwrap();
    model.apply(bytes).unwrap();
    drain(&mut model);
    assert!(model.current(), "{}", model.state());
    assert!(model.report.is_none());
    let next_seed = model
        .controller
        .as_ref()
        .unwrap()
        .inspect(|sim| {
            assert_eq!(sim.basic_source().unwrap().original_bytes(), bytes);
            sim.document().unwrap().simulation.source_seed + 1
        })
        .unwrap();
    edit(&mut model, "source", "source_seed", next_seed.to_string());
    assert_eq!(model.draft_state()["outcome"], "accepted");
    let directory = Directory::new();
    let path = directory.0.join("basic.merlin.json");
    model.save_project(Some(path.clone())).unwrap();
    drain(&mut model);
    assert_eq!(model.project_state()["status"], "saved");
    let (_, reopened) = open_idle(&path);
    reopened
        .controller
        .as_ref()
        .unwrap()
        .inspect(|sim| {
            assert_eq!(sim.document().unwrap().simulation.source_seed, next_seed);
            let basic = sim.basic_source().unwrap();
            assert_eq!(basic.original_bytes(), bytes);
            assert_ne!(basic.document().simulation.source_seed, next_seed);
        })
        .unwrap();
    assert!(application.active().is_none());
}

#[test]
fn loaded_rxmer_design_edits_only_its_bound_source_and_round_trips_the_measured_project() {
    // Independent first 50 kHz center and an OSSI-representable edit.
    const FIRST_CENTER_HZ: u64 = 85_600_000;
    const EDITED_DB: f64 = 37.25;
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
        "../../examples/workbench/upstream/full-width-iuc-performance/50khz/iuc-09.merlin.json",
    );
    let original = std::fs::read(&fixture).unwrap();
    let (app, mut model) = open_idle(&fixture);
    let accepted = |model: &Model| {
        model
            .controller
            .as_ref()
            .unwrap()
            .inspect(|simulation| {
                (
                    simulation
                        .configured_rxmer(Some(0), 0)
                        .unwrap()
                        .unwrap()
                        .readings_db,
                    simulation.options().clone(),
                    simulation.receiver_observation_policy(),
                )
            })
            .unwrap()
    };
    let baseline = accepted(&model);
    model.begin_instrument("rxmer_input").unwrap();
    drain(&mut model);
    assert!(model.begin_draft("rxmerDesigner/999").is_err());
    model.begin_draft("rxmerDesigner/1").unwrap();
    let draft = model.draft_state();
    assert_eq!(draft["options"]["loaded_rxmer_id"], "1");
    assert_eq!(draft["can_apply"], true);
    let mut design: Value =
        serde_json::from_str(draft["values"]["field/0"].as_str().unwrap()).unwrap();
    let first = design["request"]["first_active_subcarrier"]
        .as_u64()
        .unwrap() as usize;
    assert_eq!(
        design["request"]["values"]["readings_db"][0],
        baseline.0[first].unwrap()
    );
    design["recipe"]["edits"] = json!([{"scope":{"mode":"all"}, "first_hz": FIRST_CENTER_HZ,
        "last_hz":FIRST_CENTER_HZ,"value_db":EDITED_DB}]);
    let request = design.to_string();
    model.preview_rxmer_design(request.as_bytes()).unwrap();
    drain(&mut model);
    assert_eq!(accepted(&model), baseline);
    model
        .cancel_draft(draft["token"].as_str().unwrap())
        .unwrap();
    assert_eq!(accepted(&model), baseline);
    model.begin_draft("rxmerDesigner/1").unwrap();
    let draft = model.draft_state();
    model
        .apply_draft(
            "rxmerDesigner",
            draft["token"].as_str().unwrap(),
            &json!({"field/0":request}).to_string(),
        )
        .unwrap();
    drain(&mut model);
    assert_eq!(
        model.draft_state()["outcome"],
        "accepted",
        "{}",
        model.draft_state()["error"]
    );
    let mut expected = baseline;
    expected.0[first] = Some(EDITED_DB);
    assert_eq!(accepted(&model), expected);
    let directory = Directory::new();
    let destination = directory.0.join("derived.merlin.json");
    model.save_project(Some(destination.clone())).unwrap();
    drain(&mut model);
    assert_eq!(
        model.project_state()["status"],
        "saved",
        "{}",
        model.state()
    );
    let (_, mut reopened) = open_idle(&destination);
    assert_eq!(accepted(&reopened), expected);
    reopened.begin_instrument("rxmer_input").unwrap();
    drain(&mut reopened);
    reopened.begin_draft("rxmerDesigner/1").unwrap();
    let restored: Value = serde_json::from_str(
        reopened.draft_state()["values"]["field/0"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(restored["request"]["values"]["readings_db"][0], EDITED_DB);
    assert!(restored["recipe"]
        .get("edits")
        .is_none_or(|edits| edits.as_array().is_some_and(Vec::is_empty)));
    assert_eq!(std::fs::read(&fixture).unwrap(), original);
    assert!(app.active().is_none());
}
