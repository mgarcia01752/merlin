/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Real native selectors retain the actual owner and reject stale view context.
use super::super::tests::{configured, wait_for};
use super::*;
use crate::shell::{ApplicationSessions, ReplacePermission};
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

#[test]
fn saved_configured_rxmer_is_visible_before_start_and_replacement_invalidates_its_view() {
    let application = ApplicationSessions::desktop().unwrap();
    let downstream = application.snapshot(Direction::Downstream);
    let mut model = configured(application.clone());
    model.begin_instrument("rxmer_input").unwrap();
    let ideal = settle(&mut model);
    assert_eq!(ideal["snapshot"]["available"], false);
    assert_eq!(ideal["snapshot"]["viewport"]["points"], json!([]));

    // Independent original CCAP examples: first and last quarter-dB octets,
    // physical carrier indices and MHz centers in the two actual saved projects.
    for (folder, fft, count, carrier, first_db, last_db, last_mhz) in [
        ("25khz", 4096, 3792, 152, 34.0, 29.25, "180.375"),
        ("50khz", 2048, 1896, 76, 33.75, 30.0, "180.350"),
    ] {
        let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/workbench/upstream/full-width-iuc-performance")
            .join(folder)
            .join("iuc-09.merlin.json");
        model
            .open_project(
                example,
                application.snapshot(Direction::Upstream),
                ReplacePermission::DiscardConfirmed,
            )
            .unwrap();
        wait_for(|| model.poll()["preparing"] == false);
        assert!(model.report.is_none());
        model.begin_instrument("rxmer_input").unwrap();
        let view = settle(&mut model);
        assert_eq!(view["status"], "ready", "{}", view["error"]);
        let snapshot = &view["snapshot"];
        assert_eq!(snapshot["available"], true);
        assert_eq!(snapshot["measured"], true);
        assert_eq!(snapshot["selection"]["source_index"], Value::Null);
        assert!(!view["configuration_generation"]
            .as_str()
            .unwrap()
            .is_empty());
        assert_eq!(snapshot["policy"], "single");
        assert_eq!(snapshot["sources"][0]["id"], "1");
        assert_eq!(snapshot["contributors"], json!([["1", 1.0]]));
        let plot = &snapshot["viewport"];
        assert_eq!(plot["total"], fft);
        assert_eq!(plot["start"], carrier);
        assert_eq!(plot["count"], count);
        assert_eq!(plot["x_ticks"][0]["label"], "85.600");
        assert_eq!(
            plot["x_ticks"].as_array().unwrap().last().unwrap()["label"],
            last_mhz
        );
        assert_eq!(plot["points"][0]["physical_carrier"], carrier);
        assert!((plot["points"][0]["rxmer_db"].as_f64().unwrap() - first_db).abs() < 1e-10);
        let query = json!({"source_index":0,"first":carrier+count-1,"count":1}).to_string();
        model
            .request_instrument("rxmer_input", &query, &context(&view))
            .unwrap();
        let selected = settle(&mut model);
        assert_eq!(selected["snapshot"]["selection"]["source_index"], 0);
        let point = &selected["snapshot"]["viewport"]["points"][0];
        assert_eq!(point["physical_carrier"], carrier + count - 1);
        assert_eq!(point["rxmer_db"], last_db);
        let whole = json!({"first":0,"count":fft}).to_string();
        model
            .request_instrument("rxmer_input", &whole, &context(&selected))
            .unwrap();
        let whole = settle(&mut model);
        let full = &whole["snapshot"]["viewport"];
        assert_eq!(full["count"], fft);
        assert_eq!(full["points"][0]["rxmer_db"], Value::Null);
        assert_eq!(full["points"][0]["gap"], true);
        assert_eq!(full["points"][fft as usize - 1]["gap"], true);
        assert!(model
            .request_instrument("rxmer_input", &query, &context(&view))
            .is_err());
    }
    model.apply(DOCUMENT).unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert_eq!(model.instrument_state()["snapshot"], Value::Null);
    model.begin_instrument("rxmer_input").unwrap();
    assert_eq!(settle(&mut model)["snapshot"]["available"], false);
    assert_eq!(application.snapshot(Direction::Downstream), downstream);
    assert!(model.report.is_none());
}

#[test]
fn configured_rxmer_source_navigation_and_power_playback_are_passive() {
    const PLAYBACK: &[u8] =
        include_bytes!("../../../../../../examples/cli/upstream/us-synthetic-playback.json");
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(application.clone()).unwrap();
    model.apply(PLAYBACK).unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    model.begin_instrument("rxmer_input").unwrap();
    let initial = settle(&mut model);
    let output = &initial["snapshot"];
    assert_eq!(output["policy"], "interpolate");
    assert_eq!(output["measured"], false);
    assert_eq!(output["sources"].as_array().unwrap().len(), 2);
    assert_eq!(output["selection"]["source_index"], Value::Null);
    let first = output["viewport"]["start"].as_u64().unwrap();
    let preview = json!({"symbol":3, "first":first, "count":1}).to_string();
    model
        .request_instrument("rxmer_input", &preview, &context(&initial))
        .unwrap();
    let blended = settle(&mut model);
    let blend = &blended["snapshot"];
    assert_eq!(blend["contributors"], json!([["1", 0.5], ["2", 0.5]]));
    // The bundled inputs are 35 and 45 dB at this carrier. Equal power
    // weighting gives 37.5963731051 dB at symbol 3 between offsets 0 and 6.
    let effective = blend["viewport"]["points"][0]["rxmer_db"].as_f64().unwrap();
    assert!((effective - 37.596_373_105_057_56).abs() < 1e-10);
    let second = json!({"symbol":3, "source_index":1, "first":first, "count":1}).to_string();
    model
        .request_instrument("rxmer_input", &second, &context(&blended))
        .unwrap();
    let source = settle(&mut model);
    assert_eq!(source["snapshot"]["contributors"], json!([["2", 1.0]]));
    assert_eq!(
        source["snapshot"]["viewport"]["points"][0]["rxmer_db"],
        45.0
    );
    assert_eq!(source["run"], Value::Null);
    assert!(model.report.is_none());
    assert!(application.active().is_none());
}

#[test]
fn transmitter_shortcuts_keep_exact_taps_even_when_only_receiver_qam_is_retained() {
    let mut model = configured(ApplicationSessions::desktop().unwrap());
    assert!(model.begin_instrument("tx_path").is_err());
    model.start().unwrap();
    wait_for(|| model.poll()["busy"] == false);
    for (destination, kind, tap) in [
        ("tx_grid", "qam", "TxGrid"),
        ("tx_corrected", "qam", "TxPreEq"),
        ("tx_useful", "spectrum", "TxUseful"),
        ("tx_output", "spectrum", "TxOutput"),
        ("channel_input", "spectrum", "TxOutput"),
        ("channel_output", "spectrum", "ChannelOutput"),
    ] {
        model.begin_instrument(destination).unwrap();
        let view = settle(&mut model);
        let snapshot = &view["snapshot"];
        assert_eq!(snapshot["kind"], kind);
        assert_eq!(snapshot["selection"]["tap"], tap);
        if tap == "TxGrid" || tap == "TxPreEq" || tap == "TxUseful" {
            assert_eq!(snapshot["status"], "unavailable");
        }
    }
    model.begin_instrument("qam").unwrap();
    assert_eq!(
        settle(&mut model)["snapshot"]["selection"]["tap"],
        "RxEqualized"
    );
}

#[test]
fn configured_rxmer_export_requires_the_displayed_source_and_preserves_the_complete_grid() {
    use merlin::upstream::inputs::RxmerCapture;

    const PLAYBACK: &[u8] =
        include_bytes!("../../../../../../examples/cli/upstream/us-synthetic-playback.json");
    let application = ApplicationSessions::desktop().unwrap();
    let mut model = Model::new(application.clone()).unwrap();
    model.apply(PLAYBACK).unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    let original = application.snapshot(Direction::Upstream);
    model.begin_instrument("rxmer_input").unwrap();
    let combined = settle(&mut model);
    assert!(model
        .export_configured_rxmer(&context(&combined), |_| {
            panic!("An interpolated multi-source view cannot open an export picker")
        })
        .is_err());
    let first = combined["snapshot"]["viewport"]["start"].as_u64().unwrap();
    let selected = json!({"source_index":1,"symbol":3,"first":first,"count":1}).to_string();
    model
        .request_instrument("rxmer_input", &selected, &context(&combined))
        .unwrap();
    let source = settle(&mut model);
    assert!(model
        .export_configured_rxmer(&context(&combined), |_| {
            panic!("A stale viewer must never select a destination")
        })
        .is_err());

    let destination = crate::upstream::workbench::tests::Directory::new();
    let file = destination.0.join("second-source.bin");
    let uri = url::Url::from_file_path(&file).unwrap().to_string();
    // Closing the viewer while the external chooser is open must prevent the later write.
    let (opened, observed) = std::sync::mpsc::sync_channel(1);
    let (choose, chosen) = std::sync::mpsc::sync_channel(1);
    let cancelled_uri = uri.clone();
    model
        .export_configured_rxmer(&context(&source), move |_| {
            opened.send(()).unwrap();
            chosen.recv().unwrap();
            Ok(Some(cancelled_uri))
        })
        .unwrap();
    wait_for(|| observed.try_recv().is_ok());
    assert_eq!(model.instrument_state()["snapshot"], source["snapshot"]);
    model.cancel_rxmer_export();
    choose.send(()).unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert_eq!(model.rxmer_export_status()["status"], "cancelled");
    assert!(!file.exists());
    assert_eq!(std::fs::read_dir(&destination.0).unwrap().count(), 0);

    let save_uri = uri.clone();
    model
        .export_configured_rxmer(&context(&source), move |synthetic| {
            assert!(synthetic);
            Ok(Some(save_uri))
        })
        .unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    let receipt = model.rxmer_export_status();
    assert_eq!(receipt["status"], "saved", "{receipt}");
    let bytes = std::fs::read(&file).unwrap();
    let capture = RxmerCapture::from_pnm(&bytes).unwrap();
    let readings = model
        .controller
        .as_ref()
        .unwrap()
        .inspect(|simulation| {
            simulation
                .configured_rxmer(Some(1), 3)
                .unwrap()
                .unwrap()
                .readings_db
        })
        .unwrap();
    let first = usize::from(capture.header().first_active_subcarrier);
    let count = capture.raw_readings().len();
    assert!(count > 1); // The chart displayed exactly one carrier.
    assert_eq!(capture.readings_db(), &readings[first..first + count]);

    model
        .export_configured_rxmer(&context(&source), |_| Ok(None))
        .unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert_eq!(model.rxmer_export_status()["status"], "cancelled");
    model
        .export_configured_rxmer(&context(&source), |_| Ok(Some(uri)))
        .unwrap();
    wait_for(|| model.poll()["preparing"] == false);
    assert_eq!(model.rxmer_export_status()["status"], "error");
    assert_eq!(std::fs::read(file).unwrap(), bytes);
    assert_eq!(application.snapshot(Direction::Upstream), original);
    assert!(model.report.is_none() && application.active().is_none());
}

#[test]
fn correction_view_preserves_full_grid_and_signed_delay_when_zoomed_before_start() {
    let application = ApplicationSessions::desktop().unwrap();
    let downstream = application.snapshot(Direction::Downstream);
    let mut model = configured(application.clone());
    for (folder, fft, symbol) in [
        ("ideal-25khz", 4096, 0),
        ("pre-eq-multipart-ranging", 2048, 2),
    ] {
        let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/workbench/upstream")
            .join(folder)
            .join("workbench.merlin.json");
        model
            .open_project(
                project,
                application.snapshot(Direction::Upstream),
                ReplacePermission::DiscardConfirmed,
            )
            .unwrap();
        wait_for(|| model.poll()["preparing"] == false);
        model.begin_instrument("pre_eq_input").unwrap();
        let initial = settle(&mut model);
        assert_eq!(initial["snapshot"]["viewport"]["total"], fft);
        let delay = json!({"metric":"group_delay","symbol":symbol});
        model
            .request_instrument("pre_eq_input", &delay.to_string(), &context(&initial))
            .unwrap();
        let full = settle(&mut model);
        let chart = &full["snapshot"]["viewport"];
        assert_eq!(chart["axis_label"], "Group delay (ns)");
        let carrier = chart["points"]
            .as_array()
            .unwrap()
            .iter()
            .position(|p| p["value"].is_number())
            .unwrap();
        let query = json!({"metric":"group_delay","symbol":symbol,"first":carrier,"count":1});
        model
            .request_instrument("pre_eq_input", &query.to_string(), &context(&full))
            .unwrap();
        let zoom = settle(&mut model);
        let point = &zoom["snapshot"]["viewport"]["points"][0];
        assert_eq!(point["value"], chart["points"][carrier]["value"]);
        assert!(point["readout"].as_str().unwrap().ends_with("ns"));
        assert!(model
            .request_instrument("pre_eq_input", &query.to_string(), &context(&initial))
            .is_err());
        assert!(model.report.is_none());
    }
    assert_eq!(application.snapshot(Direction::Downstream), downstream);
}
