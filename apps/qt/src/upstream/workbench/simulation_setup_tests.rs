/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Combined setup tests at the actual upstream model and canonical shell boundary.
use super::Model;
use crate::shell::{
    presentation::identity, ApplicationSessions, Direction, ReplacePermission, RunCancellation,
};
use crate::upstream::workbench::tests::{configured, wait_for};
use merlin::common::Project;
use serde_json::{json, Value};
use std::{path::Path, sync::Arc};

const ALLOCATION: &str = r#"{"mode":"allocation"}"#;
const PAYLOAD: &str = r#"{"mode":"payload","value":"1500","unit":"bytes"}"#;
const PAYLOAD_BITS: &str = "12000";
const MASTER_BITS: &str = "8388608";

fn drain(model: &mut Model) {
    wait_for(|| model.poll()["preparing"] == false);
}

fn open_master(numerology: &str) -> (ApplicationSessions, Box<Model>) {
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(application.clone()).unwrap();
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/workbench/upstream/full-width-iuc-performance")
        .join(numerology)
        .join("master.merlin.json");
    model
        .open_project(
            path,
            application.snapshot(Direction::Upstream),
            ReplacePermission::RequireClean,
        )
        .unwrap();
    drain(&mut model);
    assert!(model.current(), "{}", model.state());
    (application, model)
}

#[test]
fn simulation_setup_combines_measured_iuc_and_payload_in_one_revision_and_round_trips() {
    for numerology in ["25khz", "50khz"] {
        let (application, mut model) = open_master(numerology);
        let original = application.snapshot(Direction::Upstream);
        let downstream = application.snapshot(Direction::Downstream);
        let key = identity(original.key);
        assert_eq!(model.project_state()["has_workbench"], true);
        assert_eq!(model.transmit_iuc_state()["selected"], 9);
        assert_eq!(
            model.execution_status()["policy"]["requested_bits"],
            MASTER_BITS
        );
        model.execution_control("", false).unwrap();
        drain(&mut model);
        let original_plan = model.execution_plan;
        model.simulation_setup(13, PAYLOAD, false, &key).unwrap();
        assert_eq!(model.simulation_setup_status()["pending"], true);
        assert_eq!(
            model.execution_status()["policy"]["requested_bits"],
            MASTER_BITS
        );
        drain(&mut model);
        let preview = model.simulation_setup_status();
        assert_eq!(
            preview["plan"]["policy"]["requested_bits"], PAYLOAD_BITS,
            "{preview}"
        );
        assert_eq!(preview["applied"], false);
        assert_eq!(model.execution_plan, original_plan);
        assert_eq!(model.transmit_iuc_state()["selected"], 9);
        assert_eq!(application.snapshot(Direction::Upstream), original);
        model.cancel_simulation_setup();
        assert!(model.simulation_setup_status()["plan"].is_null());

        model.simulation_setup(13, PAYLOAD, true, &key).unwrap();
        model.cancel_simulation_setup();
        drain(&mut model);
        assert_eq!(application.snapshot(Direction::Upstream), original);
        assert_eq!(model.execution_plan, original_plan);
        model.simulation_setup(13, PAYLOAD, true, &key).unwrap();
        drain(&mut model);
        let applied = model.simulation_setup_status();
        assert_eq!(applied["applied"], true, "{applied}");
        assert_eq!(applied["plan"], preview["plan"]);
        assert_eq!(model.transmit_iuc_state()["selected"], 13);
        assert_eq!(model.execution_status()["plans"][0], preview["plan"]);
        let accepted = application.snapshot(Direction::Upstream);
        assert_eq!(accepted.key.session, original.key.session);
        let previous_generation: u64 = original.key.generation.to_string().parse().unwrap();
        assert_eq!(
            accepted.key.generation.to_string(),
            (previous_generation + 1).to_string()
        );
        assert!(accepted.dirty);
        assert!(application.active().is_none());
        assert_eq!(application.snapshot(Direction::Downstream), downstream);

        let bytes = model
            .controller
            .as_ref()
            .unwrap()
            .project_document()
            .unwrap();
        let restored = Project::from_bytes(&bytes)
            .unwrap()
            .upstream_simulation()
            .unwrap();
        assert_eq!(
            restored
                .configuration()
                .unwrap()
                .us_configuration
                .selected_profile()
                .iuc(),
            13
        );
        assert_eq!(
            restored.preview().unwrap().execution,
            model.execution_plan.unwrap().1
        );
        assert!(model.simulation_setup(9, ALLOCATION, true, &key).is_err());
        assert_eq!(application.snapshot(Direction::Upstream), accepted);
    }
}

#[test]
fn simulation_setup_validation_and_noop_preserve_actual_report_and_accepted_preview() {
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = configured(application.clone());
    let report_key = identity(model.key.unwrap());
    model.execution_control("", false).unwrap();
    drain(&mut model);
    let accepted = model.execution_plan;
    let before = application.snapshot(Direction::Upstream);
    model.start().unwrap();
    assert_eq!(model.execution_status()["policy"]["mode"], "allocation");
    assert!(model
        .simulation_setup(5, PAYLOAD, true, &report_key)
        .is_err());
    wait_for(|| model.poll()["busy"] == false);
    let (token, report) = model.report.clone().unwrap();
    for (iuc, entry) in [
        (7, PAYLOAD),
        (5, r#"{"mode":"payload","value":"0","unit":"bits"}"#),
    ] {
        assert!(model
            .simulation_setup(iuc, entry, true, &report_key)
            .is_err());
    }
    let huge = json!({"mode":"payload","value":u64::MAX.to_string(),"unit":"bits"});
    model
        .simulation_setup(5, &huge.to_string(), true, &report_key)
        .unwrap();
    drain(&mut model);
    assert!(!model.simulation_setup_status()["error"]
        .as_str()
        .unwrap()
        .is_empty());
    assert!(model.error.message().is_empty());
    model
        .simulation_setup(5, ALLOCATION, true, &report_key)
        .unwrap();
    drain(&mut model);
    assert_eq!(model.simulation_setup_status()["applied"], true);
    assert_eq!(application.snapshot(Direction::Upstream), before);
    assert_eq!(accepted, model.execution_plan);
    let (current, current_report) = model.report.as_ref().unwrap();
    assert_eq!(*current, token);
    assert!(Arc::ptr_eq(&report, current_report));
}

/// Supplies the active-run cancellation target used by the setup test.
struct ActiveControl;
impl RunCancellation for ActiveControl {
    fn request_cancel(&self) {
        panic!("Simulation Setup cannot cancel an active direction");
    }
}

#[test]
fn simulation_setup_racing_downstream_run_or_replaced_source_cannot_commit() {
    let (application, mut model) = open_master("50khz");
    let before = application.snapshot(Direction::Upstream);
    let original = identity(before.key);
    let downstream = application.configure_downstream(true).unwrap();
    model.simulation_setup(9, PAYLOAD, true, &original).unwrap();
    let lease = application
        .begin(downstream, Arc::new(ActiveControl))
        .unwrap();
    application.acknowledge_pause(lease.token(), true).unwrap();
    drain(&mut model);
    assert!(model.simulation_setup_status()["error"]
        .as_str()
        .unwrap()
        .contains("active"));
    assert_eq!(
        model.execution_status()["policy"]["requested_bits"],
        MASTER_BITS
    );
    assert_eq!(application.snapshot(Direction::Upstream), before);
    assert_eq!(application.active().unwrap().token, lease.token());
    assert!(application
        .configure_idle_upstream_if(before.key, true)
        .is_err());
    assert!(model
        .simulation_setup(13, PAYLOAD, false, &original)
        .is_err());
    application.finish(lease).unwrap();
    model
        .simulation_setup(13, PAYLOAD, true, &original)
        .unwrap();
    let replacement = application.configure_upstream(true).unwrap();
    drain(&mut model);
    assert!(model.simulation_setup_status()["error"]
        .as_str()
        .unwrap()
        .contains("changed"));
    assert_eq!(application.snapshot(Direction::Upstream).key, replacement);
}

#[test]
fn simulation_setup_distinguishes_genuine_new_from_initial_and_failed_file_intent() {
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(application.clone()).unwrap();
    assert_eq!(model.project_state()["has_workbench"], false);
    model.request_project_new().unwrap();
    model.resolve_project(false, true).unwrap();
    assert_eq!(model.project_state()["has_workbench"], false);
    model.request_project_new().unwrap();
    model.resolve_project(false, false).unwrap();
    let created = application.snapshot(Direction::Upstream);
    assert_eq!(model.project_state()["has_workbench"], true);
    assert_eq!(model.state()["configured"], false);
    assert_eq!(model.execution_status()["policy"], Value::Null);
    assert!(model
        .simulation_setup(9, PAYLOAD, true, &identity(created.key))
        .is_err());
    let absent =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("missing-simulation-setup-project.merlin.json");
    model
        .open_project(absent, created, ReplacePermission::RequireClean)
        .unwrap();
    drain(&mut model);
    assert_eq!(model.project_state()["status"], "rejected");
    assert_eq!(model.project_state()["has_workbench"], true);
    assert_eq!(application.snapshot(Direction::Upstream), created);
}

#[test]
fn simulation_setup_policy_only_keeps_immutable_captured_control_and_measurement_owners() {
    let bytes = include_bytes!(
        "../../../../../examples/measurements/upstream/measured/capture-driven.json"
    );
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(application).unwrap();
    model.apply(bytes).unwrap();
    drain(&mut model);
    let key = identity(model.key.unwrap());
    let selected = model.transmit_iuc.selected.unwrap();
    assert_eq!(model.transmit_iuc_state()["editable"], false);
    model
        .simulation_setup(i32::from(selected), PAYLOAD, true, &key)
        .unwrap();
    drain(&mut model);
    let status = model.simulation_setup_status();
    assert_eq!(status["applied"], true, "{status}");
    assert_eq!(
        model.execution_status()["policy"]["requested_bits"],
        PAYLOAD_BITS
    );
    model
        .controller
        .as_ref()
        .unwrap()
        .inspect_with_source(|_, source| assert_eq!(source, Some(bytes.as_slice())))
        .unwrap();
}

#[test]
fn simulation_setup_admits_pair_when_changing_only_the_iuc_would_exceed_the_sample_budget() {
    use crate::upstream::PreparedSession;
    let (application, mut model) = open_master("50khz");
    let original = model
        .controller
        .as_ref()
        .unwrap()
        .project_document()
        .unwrap();
    let ceiling = model
        .controller
        .as_ref()
        .unwrap()
        .inspect(|simulation| simulation.preview().unwrap().received_samples)
        .unwrap();
    let mut saved: Value = serde_json::from_slice(&original).unwrap();
    saved["contents"]["options"]["maximum_samples"] = ceiling.into();
    let limited = Project::from_bytes(&serde_json::to_vec(&saved).unwrap()).unwrap();
    let session = PreparedSession::from_project(&limited, application.budget()).unwrap();
    let ready = application.configure_upstream(true).unwrap();
    model.attach_recovery(Some(session), None, ready);
    let original_key = identity(ready);
    let original_amount = r#"{"mode":"payload","value":"1","unit":"mib"}"#;
    model
        .simulation_setup(13, original_amount, true, &original_key)
        .unwrap();
    drain(&mut model);
    assert!(model.simulation_setup_status()["error"]
        .as_str()
        .unwrap()
        .contains("experiment.samples"));
    assert_eq!(model.key, Some(ready));
    assert_eq!(model.transmit_iuc_state()["selected"], 9);
    assert_eq!(
        model.execution_status()["policy"]["requested_bits"],
        MASTER_BITS
    );
    model
        .simulation_setup(13, PAYLOAD, true, &original_key)
        .unwrap();
    drain(&mut model);
    assert_eq!(
        model.simulation_setup_status()["applied"],
        true,
        "{}",
        model.simulation_setup_status()
    );
    assert_eq!(model.transmit_iuc_state()["selected"], 13);
    assert_eq!(
        model.execution_status()["policy"]["requested_bits"],
        PAYLOAD_BITS
    );
}
