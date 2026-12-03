/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Native selection rollback, grant planning and actual retained input regressions.
use super::Model;
use crate::{
    shell::{ApplicationSessions, Direction, ReplacePermission},
    upstream::workbench::tests::wait_for,
};
use merlin::{common::Project, upstream::inputs::MeasuredExperiment};
use serde_json::{json, Value};
use std::{path::Path, sync::Arc};

const FULL_WIDTH_PROJECT: &str =
    "../../examples/workbench/upstream/full-width-iuc-performance/50khz/iuc-09.merlin.json";
const BASIC: &[u8] = include_bytes!("../../../../../examples/cli/upstream/basic-mixed-50khz.json");

fn drain(model: &mut Model) {
    wait_for(|| model.poll()["preparing"] == false);
}

#[test]
fn transmit_iuc_replans_accepted_payload_and_preserves_exact_inputs_and_saved_policies() {
    let host = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(host.clone()).unwrap();
    let before_ds = host.snapshot(Direction::Downstream);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FULL_WIDTH_PROJECT);
    let input: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let mut expected: Value =
        serde_json::from_str(input["contents"]["input"]["document"].as_str().unwrap()).unwrap();
    model
        .open_project(
            path,
            host.snapshot(Direction::Upstream),
            ReplacePermission::RequireClean,
        )
        .unwrap();
    drain(&mut model);
    let original = host.snapshot(Direction::Upstream);
    let view = model.transmit_iuc_state();
    assert_eq!(view["selected"], 9);
    assert_eq!(view["editable"], true);
    let labels: Vec<_> = view["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|choice| {
            assert_eq!(choice["available"], true);
            choice["label"].as_str().unwrap().to_owned()
        })
        .collect();
    assert_eq!(
        labels,
        [
            "IUC 9 · 2048-QAM",
            "IUC 10 · 1024-QAM",
            "IUC 11 · 512-QAM",
            "IUC 12 · 256-QAM",
            "IUC 13 · 16-QAM"
        ]
    );
    model.select_transmit_iuc(9).unwrap();
    assert_eq!(host.snapshot(Direction::Upstream), original);
    model.execution_control("", false).unwrap();
    drain(&mut model);
    let original_plan = model.execution_plan.unwrap().1;
    model.select_transmit_iuc(13).unwrap();
    assert_eq!(model.transmit_iuc_state()["selected"], 9);
    assert_eq!(model.transmit_iuc_state()["editable"], false);
    assert_eq!(model.execution_plan.unwrap().1, original_plan);
    assert!(model.start().is_err());
    drain(&mut model);
    assert_eq!(model.error.message(), "");
    assert_eq!(model.transmit_iuc_state()["selected"], 13);
    let (generation, plan) = model.execution_plan.unwrap();
    assert_ne!(generation, original.key);
    assert_eq!(plan.policy, original_plan.policy);
    assert!(plan.grants > original_plan.grants);
    assert!(host.snapshot(Direction::Upstream).dirty);
    assert!(host.active().is_none());
    assert_eq!(before_ds, host.snapshot(Direction::Downstream));

    let saved = model
        .controller
        .as_ref()
        .unwrap()
        .project_document()
        .unwrap();
    let actual: Value = serde_json::from_slice(&saved).unwrap();
    expected["configuration"]["simulation"]["selected_iuc"] = json!(13);
    expected["configuration"]["presets"][0]["assignment"]["assigned_iucs"] = json!([13]);
    let source: Value =
        serde_json::from_str(actual["contents"]["input"]["document"].as_str().unwrap()).unwrap();
    assert_eq!(
        source, expected,
        "only one synthetic assignment and its selected grant may change"
    );
    assert_eq!(actual["contents"]["options"], input["contents"]["options"]);
    assert_eq!(
        actual["contents"]["receiver_observations"],
        input["contents"]["receiver_observations"]
    );
    let reopened = Project::from_bytes(&saved)
        .unwrap()
        .upstream_simulation()
        .unwrap();
    assert_eq!(
        reopened
            .execution_plan(reopened.options().execution_policy)
            .unwrap(),
        plan
    );
    assert_eq!(
        reopened
            .configuration()
            .unwrap()
            .us_configuration
            .selected_profile()
            .iuc(),
        13
    );
}

#[test]
fn transmit_iuc_preserves_results_preview_and_revision_on_rejection_or_cancellation() {
    let host = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(host.clone()).unwrap();
    model.apply(BASIC).unwrap();
    drain(&mut model);
    model.execution_control("", false).unwrap();
    drain(&mut model);
    let plan = model.execution_plan;
    model.start().unwrap();
    assert!(model.select_transmit_iuc(13).is_err());
    wait_for(|| model.poll()["busy"] == false);
    let (previous_token, previous_report) = model.report.clone().unwrap();
    let snapshot = host.snapshot(Direction::Upstream);
    for unsupported in [-1, 7, 256] {
        assert!(model.select_transmit_iuc(unsupported).is_err());
    }
    model.begin_draft("source").unwrap();
    assert_eq!(model.transmit_iuc_state()["editable"], false);
    assert!(model.select_transmit_iuc(13).is_err());
    let token = model.draft_state()["token"].as_str().unwrap().to_owned();
    model.cancel_draft(&token).unwrap();
    model.select_transmit_iuc(13).unwrap();
    model.stop().unwrap();
    drain(&mut model);
    assert_eq!(model.execution_plan, plan);
    assert_eq!(host.snapshot(Direction::Upstream), snapshot);
    assert_eq!(model.transmit_iuc_state()["selected"], 5);
    let (current_token, current_report) = model.report.as_ref().unwrap();
    assert_eq!(*current_token, previous_token);
    assert!(Arc::ptr_eq(current_report, &previous_report));

    model.select_transmit_iuc(13).unwrap();
    drain(&mut model);
    assert_eq!(model.error.message(), "");
    assert_eq!(model.transmit_iuc_state()["selected"], 13);
    assert!(model.report.is_none());
    let saved = model
        .controller
        .as_ref()
        .unwrap()
        .project_document()
        .unwrap();
    let reopened = Project::from_bytes(&saved)
        .unwrap()
        .upstream_simulation()
        .unwrap();
    assert_eq!(
        reopened
            .basic_source()
            .unwrap()
            .document()
            .simulation
            .selected_iuc,
        13
    );
}

#[test]
fn transmit_iuc_never_bypasses_explicit_basic_assignment_or_captured_controls() {
    let mut recipe: Value = serde_json::from_slice(BASIC).unwrap();
    recipe["simulation"]["assigned_iucs"] = json!([5]);
    let host = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(host.clone()).unwrap();
    model.apply(&serde_json::to_vec(&recipe).unwrap()).unwrap();
    drain(&mut model);
    let view = model.transmit_iuc_state();
    assert_eq!(view["choices"][1]["iuc"], 13);
    assert_eq!(view["choices"][1]["available"], false);
    let before = host.snapshot(Direction::Upstream);
    assert!(model.select_transmit_iuc(13).is_err());
    assert_eq!(host.snapshot(Direction::Upstream), before);

    let bytes = include_bytes!(
        "../../../../../examples/measurements/upstream/measured/capture-driven.json"
    );
    let plan = MeasuredExperiment::from_json(bytes).unwrap();
    assert!(!plan.ucd_fragments.is_empty());
    assert!(plan.with_synthetic_transmit_iuc(13).is_err());
    assert_eq!(plan.original_bytes(), Some(bytes.as_slice()));
}

#[test]
fn transmit_iuc_switch_keeps_original_and_derived_rxmer_octets_and_designer_baseline() {
    use merlin::upstream::inputs::RxmerCapture;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FULL_WIDTH_PROJECT);
    let project: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let source = project["contents"]["input"]["document"].as_str().unwrap();
    let original = MeasuredExperiment::from_json(source.as_bytes()).unwrap();
    let capture = &original.rxmer[0];
    let decoded = RxmerCapture::from_pnm(&capture.bytes).unwrap();
    let header = decoded.header();
    let first_hz = u64::from(header.subcarrier_zero_hz)
        + u64::from(header.first_active_subcarrier)
            * u64::from(header.subcarrier_spacing_khz)
            * crate::shared::presentation::constants::HERTZ_PER_KILOHERTZ as u64;
    let mut editor: Value =
        serde_json::from_str(&original.rxmer_source_design(capture.id).unwrap()).unwrap();
    // Use the exact first measured carrier; the deliberately different value creates one derivative.
    editor["recipe"]["edits"] =
        json!([{"scope":{"mode":"all"},"first_hz":first_hz,"last_hz":first_hz,"value_db":40.0}]);
    let edited = original
        .with_rxmer_source_design(capture.id, &editor.to_string())
        .unwrap();
    let before: Value = serde_json::from_str(&edited.to_json().unwrap()).unwrap();
    assert_eq!(before["rxmer_edits"].as_array().unwrap().len(), 1);
    let changed = edited.with_synthetic_transmit_iuc(13).unwrap();
    let reopened = MeasuredExperiment::from_json(changed.to_json().unwrap().as_bytes()).unwrap();
    let after: Value = serde_json::from_slice(reopened.original_bytes().unwrap()).unwrap();
    assert_eq!(after["rxmer_edits"], before["rxmer_edits"]);
    assert_eq!(reopened.rxmer, original.rxmer);
    assert_eq!(
        reopened.rxmer_source_design(capture.id).unwrap(),
        edited.rxmer_source_design(capture.id).unwrap()
    );
    assert_eq!(reopened.configuration.simulation.selected_iuc, 13);
}

#[test]
fn transmit_iuc_rejected_by_actual_sample_budget_retains_the_accepted_plan() {
    use crate::upstream::PreparedSession;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FULL_WIDTH_PROJECT);
    let bytes = std::fs::read(path).unwrap();
    let original = Project::from_bytes(&bytes)
        .unwrap()
        .upstream_simulation()
        .unwrap();
    let initial_plan = original.preview().unwrap();
    // An explicit total sample ceiling admits the current stress profile exactly. The
    // lower-loading IUC would need additional complete grants for the same payload.
    let mut limited: Value = serde_json::from_slice(&bytes).unwrap();
    limited["contents"]["options"]["maximum_samples"] = initial_plan.received_samples.into();
    let limited = Project::from_bytes(&serde_json::to_vec(&limited).unwrap()).unwrap();
    let host = ApplicationSessions::desktop().unwrap();
    let session = PreparedSession::from_project(&limited, host.budget()).unwrap();
    let key = host.configure_upstream(true).unwrap();
    let mut model = Model::new(host.clone()).unwrap();
    model.attach_recovery(Some(session), None, key);
    model.execution_control("", false).unwrap();
    drain(&mut model);
    assert_eq!(model.execution_plan.unwrap().1, initial_plan.execution);
    let before = host.snapshot(Direction::Upstream);
    model.select_transmit_iuc(13).unwrap();
    drain(&mut model);
    assert!(
        model.error.message().contains("experiment.samples"),
        "{}",
        model.error.message()
    );
    assert_eq!(model.transmit_iuc_state()["selected"], 9);
    assert_eq!(model.execution_plan.unwrap(), (key, initial_plan.execution));
    assert_eq!(host.snapshot(Direction::Upstream), before);
}
