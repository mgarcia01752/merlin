/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Real native selectors retain the actual owner and reject stale view context.
use super::super::tests::{configured, wait_for};
use super::*;
use crate::shell::ApplicationSessions;
use merlin::upstream::{ConfigurationDocument, ReceiverObservationPolicy, ReportJson, Simulation};
use std::sync::Arc;

const DOCUMENT: &[u8] = include_bytes!("../../../../../../examples/cli/upstream/us-50khz.json");

fn settle(model: &mut Model) -> Value {
    wait_for(|| model.poll()["preparing"] == false);
    model.instrument_state()
}

fn context(view: &Value) -> String {
    json!({"query_sequence":view["query_sequence"],"session_token":view["session_token"],
        "configuration_generation":view["configuration_generation"],"run":view["run"]})
    .to_string()
}

#[test]
fn native_fec_soft_queries_are_passive_and_stale_or_cancelled_replacements_keep_owners() {
    let application = ApplicationSessions::desktop().unwrap();
    let downstream = application.snapshot(Direction::Downstream);
    let mut model = configured(application.clone());
    model.start().unwrap();
    wait_for(|| model.poll()["busy"] == false);
    let retained = Arc::clone(&model.report.as_ref().unwrap().1);
    let original = retained.value().to_json().unwrap();
    model.begin_instrument("fec").unwrap();
    let words = settle(&mut model);
    assert_eq!(words["snapshot"]["selection"]["mode"], "words");
    let request = words["snapshot"]["choices"]["mode_requests"]["soft_cells"].to_string();
    model
        .request_instrument("fec", &request, &context(&words))
        .unwrap();
    let cells = settle(&mut model);
    assert_eq!(cells["snapshot"]["status"], "ready");
    assert!(model
        .request_instrument("fec", &request, &context(&words))
        .is_err());
    assert_eq!(model.instrument_state()["snapshot"], cells["snapshot"]);
    model.begin_instrument("fec").unwrap();
    let words = settle(&mut model);
    let input = words["snapshot"]["choices"]["mode_requests"]["soft_word"].to_string();
    model
        .request_instrument("fec", &input, &context(&words))
        .unwrap();
    model.stop().unwrap();
    let cancelled = settle(&mut model);
    assert_eq!(cancelled["status"], "unavailable");
    assert_eq!(cancelled["snapshot"], words["snapshot"]);
    assert!(model.controller.is_some());
    assert!(Arc::ptr_eq(&retained, &model.report.as_ref().unwrap().1));
    assert_eq!(retained.value().to_json().unwrap(), original);
    assert_eq!(application.snapshot(Direction::Downstream), downstream);
    assert!(application.active().is_none());
}

fn response(source: &str, metric: &str) -> String {
    json!({"source":source,"metric":metric,"grant_symbol":0,"retained_index":0,
        "first":0,"count":0})
    .to_string()
}

#[test]
fn idle_configured_response_is_passive_and_missing_received_history_stays_unavailable() {
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = configured(application.clone());
    let downstream = application.snapshot(Direction::Downstream);
    let upstream = application.snapshot(Direction::Upstream);
    let original = model
        .controller
        .as_ref()
        .unwrap()
        .inspect(|simulation| {
            simulation
                .document()
                .unwrap()
                .original_bytes()
                .unwrap()
                .to_vec()
        })
        .unwrap();
    assert!(model.begin_instrument("qam").is_err());
    model.begin_instrument("response").unwrap();
    assert!(model.controller.is_none());
    assert_eq!(model.instrument_state()["status"], "loading");
    let first = settle(&mut model);
    assert_eq!(first["status"], "ready", "{first}");
    assert_eq!(
        first["snapshot"]["metadata"]["reference_plane"],
        "configured_deterministic_physical_h"
    );
    assert_eq!(first["run"], Value::Null);
    model
        .request_instrument(
            "response",
            &response("received_estimate", "amplitude"),
            &context(&first),
        )
        .unwrap();
    let absent = settle(&mut model);
    assert_eq!(absent["status"], "ready");
    assert_eq!(absent["snapshot"]["status"], "unavailable");
    assert_eq!(absent["snapshot"]["viewport"]["points"], json!([]));
    assert_eq!(application.snapshot(Direction::Downstream), downstream);
    assert_eq!(application.snapshot(Direction::Upstream), upstream);
    assert!(application.active().is_none());
    assert!(model.report.is_none());
    model
        .controller
        .as_ref()
        .unwrap()
        .inspect(|simulation| {
            assert_eq!(
                simulation.document().unwrap().original_bytes().unwrap(),
                original
            )
        })
        .unwrap();
}

#[test]
fn workbench_retains_one_actual_estimate_without_changing_recovery_or_public_defaults() {
    let document = ConfigurationDocument::from_json(DOCUMENT).unwrap();
    let (configuration, options) = document.prepare().unwrap();
    let mut reference = Simulation::new(options).unwrap();
    reference.configure(configuration).unwrap();
    let reference = reference.run().unwrap();
    assert!(reference.receiver_observations().frames.is_empty());
    assert_eq!(
        ReceiverObservationPolicy::default().info().maximum_frames,
        0
    );
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = configured(application.clone());
    model.start().unwrap();
    wait_for(|| model.poll()["busy"] == false);
    let retained = Arc::clone(&model.report.as_ref().unwrap().1);
    let actual = retained.value();
    assert_eq!(actual.receiver_observations().frames.len(), 1);
    assert_eq!(actual.compared_source_bits, reference.compared_source_bits);
    assert_eq!(actual.bit_errors, reference.bit_errors);
    assert_eq!(actual.reference_recovered, reference.reference_recovered);
    model.begin_instrument("response").unwrap();
    let configured = settle(&mut model);
    model
        .request_instrument(
            "response",
            &response("received_estimate", "phase"),
            &context(&configured),
        )
        .unwrap();
    let received = settle(&mut model);
    assert_eq!(received["snapshot"]["status"], "ready", "{received}");
    assert_eq!(
        received["snapshot"]["choices"]["frames"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        received["snapshot"]["metadata"]["frame"]["identity"]["run"],
        actual.receiver_observations().frames[0]
            .identity
            .run
            .to_string()
    );
    assert!(Arc::ptr_eq(&model.report.as_ref().unwrap().1, &retained));
    assert!(application.active().is_none());
}

#[test]
fn superseded_query_context_cancellation_and_configuration_changes_preserve_science() {
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = configured(application.clone());
    model.begin_instrument("response").unwrap();
    let first = settle(&mut model);
    model
        .request_instrument(
            "response",
            &response("cm_pre_eq", "phase"),
            &context(&first),
        )
        .unwrap();
    let second = settle(&mut model);
    assert_ne!(first["query_sequence"], second["query_sequence"]);
    assert!(model
        .request_instrument(
            "response",
            &response("physical_channel", "amplitude"),
            &context(&first)
        )
        .unwrap_err()
        .contains("context changed"));
    assert_eq!(model.instrument_state()["snapshot"], second["snapshot"]);
    model
        .request_instrument(
            "response",
            &response("physical_channel", "amplitude"),
            &context(&second),
        )
        .unwrap();
    model.stop().unwrap();
    assert_eq!(settle(&mut model)["status"], "unavailable");
    assert_eq!(model.instrument_state()["snapshot"], second["snapshot"]);
    assert!(model.controller.is_some());
    assert!(application.active().is_none());
    model.begin_instrument("response").unwrap();
    application.configure_upstream(true).unwrap();
    let stale = settle(&mut model);
    assert_eq!(stale["status"], "error");
    assert_eq!(stale["snapshot"], Value::Null);
    assert!(model.controller.is_some());
}

#[test]
fn workspace_inspection_validation_and_apply_are_distinct_and_direction_scoped() {
    const BASIC: &[u8] = include_bytes!(
        "../../../../../../docs/development/features/simplified-ofdma/vectors/mixed-50khz.json"
    );
    // The independent mixed recipe schedules IUC 5 and advertises IUC 13.
    const ADVERTISED: u8 = 13;
    const ORIGINAL: u8 = 5;
    let application = ApplicationSessions::desktop().unwrap();
    let downstream = application.snapshot(Direction::Downstream);
    let mut model = Model::new(application.clone()).unwrap();
    model.apply(BASIC).unwrap();
    settle(&mut model);
    let starting = application.snapshot(Direction::Upstream);
    model.begin_draft("basic").unwrap();
    let token = model.draft_state()["token"].as_str().unwrap().to_owned();
    model.begin_instrument("workspace").unwrap();
    let initial = settle(&mut model);
    assert_eq!(initial["snapshot"]["selected_iuc"], ORIGINAL);
    let validation = json!({"iuc":ADVERTISED,"validate":true}).to_string();
    model
        .request_instrument("workspace", &validation, &context(&initial))
        .unwrap();
    let validated = settle(&mut model);
    assert_eq!(
        validated["snapshot"]["validated_iuc"], ADVERTISED,
        "{validated}"
    );
    assert_eq!(validated["snapshot"]["selected_iuc"], ORIGINAL);
    assert_eq!(application.snapshot(Direction::Upstream), starting);
    let changes = json!({"selected_iuc": ADVERTISED}).to_string();
    model.apply_draft("basic", &token, &changes).unwrap();
    model.cancel_draft(&token).unwrap();
    settle(&mut model);
    assert_eq!(application.snapshot(Direction::Upstream), starting);
    model.begin_draft("basic").unwrap();
    let new_token = model.draft_state()["token"].as_str().unwrap().to_owned();
    assert!(model.apply_draft("basic", &token, &changes).is_err());
    model.apply_draft("basic", &new_token, &changes).unwrap();
    settle(&mut model);
    assert_eq!(model.draft_state()["outcome"], "accepted");
    model.begin_instrument("workspace").unwrap();
    let changed = settle(&mut model);
    assert_eq!(changed["snapshot"]["selected_iuc"], ADVERTISED);
    assert_eq!(
        changed["snapshot"]["profile"]["assigned_iucs"],
        json!([ADVERTISED])
    );
    let schedule = &changed["snapshot"]["schedule"];
    assert_eq!(
        schedule["profiles"][0],
        json!({"iuc":ORIGINAL,"scheduled":false,"grants":"0"})
    );
    assert_eq!(
        schedule["profiles"][1],
        json!({"iuc":ADVERTISED,"scheduled":true,"grants":schedule["plan"]["grants"]})
    );
    assert_ne!(starting.key, application.snapshot(Direction::Upstream).key);
    assert_eq!(application.snapshot(Direction::Downstream), downstream);
    assert!(application.active().is_none());
}

#[test]
fn workspace_grant_map_uses_the_accepted_schedule_and_advertised_iucs() {
    // The shipped 50 kHz grant carries up to 1,976 meaningful bits.
    const ONE_MIB: &str = r#"{"mode":"payload","value":"1","unit":"mib"}"#;
    let mut model = configured(ApplicationSessions::desktop().unwrap());
    model.execution_control(ONE_MIB, false).unwrap();
    settle(&mut model);
    assert_eq!(model.execution_status()["plans"][0]["grants"], "4246");
    model.begin_instrument("workspace").unwrap();
    let initial = settle(&mut model);
    let schedule = &initial["snapshot"]["schedule"];
    assert_eq!(schedule["plan"]["policy"]["mode"], "allocation");
    assert_eq!(schedule["profiles"][0]["grants"], "1");

    model.execution_control(ONE_MIB, true).unwrap();
    settle(&mut model);
    let generation = model.key;
    model.begin_instrument("workspace").unwrap();
    let applied = settle(&mut model);
    let schedule = &applied["snapshot"]["schedule"];
    assert_eq!(applied["snapshot"]["repetitions"], 1);
    assert_eq!(schedule["plan"]["policy"]["requested_bits"], "8388608");
    assert_eq!(schedule["plan"]["frames"], "8492");
    assert_eq!(
        schedule["profiles"],
        json!([
            {"iuc":5, "scheduled":true, "grants":"4246"},
            {"iuc":13, "scheduled":false, "grants":"0"}
        ])
    );
    model
        .request_instrument("workspace", r#"{"iuc":13}"#, &context(&applied))
        .unwrap();
    let alternate = settle(&mut model);
    assert_eq!(alternate["snapshot"]["viewed_iuc"], 13);
    assert_eq!(alternate["snapshot"]["schedule"], *schedule);
    assert_eq!(model.key, generation);
    assert!(model.report.is_none());
}

#[test]
fn pilot_workspace_preserves_the_scheduled_iuc_and_transports_original_cells() {
    let basic = include_bytes!(
        "../../../../../../docs/development/features/simplified-ofdma/vectors/mixed-50khz.json"
    );
    let application = ApplicationSessions::desktop().unwrap();
    let downstream = application.snapshot(Direction::Downstream);
    let mut model = Model::new(application.clone()).unwrap();
    model.apply(basic).unwrap();
    settle(&mut model);
    let generation = model.key;
    model.begin_instrument("workspace").unwrap();
    let initial = settle(&mut model);
    // Independent mixed-recipe oracle: IUC 13 is unscheduled, and carrier 74
    // is the first carrier of the edge minislot (50 kHz, pattern 1, symbol 0).
    let request = json!({"iuc":13,"pilot":{"mode":"configured","first_carrier":74,
        "carrier_count":1,"first_symbol":0,"symbol_count":1,"frame_index":0}});
    model
        .request_instrument("workspace", &request.to_string(), &context(&initial))
        .unwrap();
    let result = settle(&mut model);
    let snapshot = &result["snapshot"];
    assert_eq!(snapshot["viewed_iuc"], 13);
    assert_eq!(snapshot["selected_iuc"], 5);
    assert_eq!(snapshot["pilot"]["mode"], "configured");
    assert_eq!(
        snapshot["pilot"]["cells"][0]["detail"]["role"],
        "known_pilot"
    );
    assert_eq!(
        snapshot["pilot"]["cells"][0]["detail"]["frequency_hz"],
        58_000_000
    );
    assert!(snapshot["pilot"]["grant_id"].is_null());
    assert_eq!(application.snapshot(Direction::Downstream), downstream);
    assert_eq!(model.key, generation);
    assert!(model.report.is_none());
}

#[test]
fn iuc_performance_belongs_to_current_run_and_does_not_survive_project_reopen() {
    use crate::shell::ReplacePermission;
    let application = ApplicationSessions::desktop().unwrap();
    let downstream = application.snapshot(Direction::Downstream);
    let mut model = configured(application.clone());
    assert!(model.begin_instrument("iuc_performance").is_err());
    model.start().unwrap();
    assert!(model.begin_instrument("iuc_performance").is_err());
    wait_for(|| model.poll()["busy"] == false);
    assert!(model.current_performance_run());
    let retained = Arc::clone(&model.report.as_ref().unwrap().1);
    let original = retained.value().iuc_performance(0, 0).unwrap();
    model.begin_instrument("iuc_performance").unwrap();
    let view = settle(&mut model);
    let snapshot = &view["snapshot"];
    assert_eq!(snapshot["run_id"], original.run_id.to_string());
    assert_eq!(snapshot["iuc"], original.iuc);
    assert_eq!(snapshot["fec"], json!(original.fec));
    assert_eq!(snapshot["verification"], json!(original.verification));
    let start = snapshot["viewport"]["start"].as_u64().unwrap() as usize;
    let count = snapshot["viewport"]["count"].as_u64().unwrap() as usize;
    for index in 0..count {
        let actual = &original.carriers[start + index];
        assert_eq!(snapshot["viewport"]["points"][index], json!(actual.mer_db));
        assert_eq!(
            snapshot["viewport"]["frequencies"][index],
            json!(actual.frequency_hz)
        );
    }
    let selection = json!({"first":start,"count":1,"full_fft":true}).to_string();
    model
        .request_instrument("iuc_performance", &selection, &context(&view))
        .unwrap();
    let one = settle(&mut model);
    assert_eq!(one["snapshot"]["viewport"]["count"], 1);
    assert!(model
        .request_instrument("iuc_performance", &selection, &context(&view))
        .is_err());
    assert!(Arc::ptr_eq(&retained, &model.report.as_ref().unwrap().1));
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/workbench/upstream/ideal-25khz/workbench.merlin.json");
    model
        .open_project(
            example,
            application.snapshot(Direction::Upstream),
            ReplacePermission::DiscardConfirmed,
        )
        .unwrap();
    wait_for(|| !model.poll()["preparing"].as_bool().unwrap());
    assert!(!model.current_performance_run());
    assert_eq!(model.instrument_state()["snapshot"], Value::Null);
    assert!(model.begin_instrument("iuc_performance").is_err());
    assert_eq!(application.snapshot(Direction::Downstream), downstream);
}
