/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Real worker admission against isolated downstream and upstream Workbench owners.
use super::super::recovery::tests::{blank, options};
use super::*;
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
const WATCHDOG: Duration = Duration::from_secs(30);
const POLL: Duration = Duration::from_millis(2);
const RX: &str = "examples/workbench/downstream/single/rxmer.bin";
const PROFILE: &str = "examples/workbench/downstream/single/modulation-profile.bin";
const RESPONSE: &str = "examples/workbench/downstream/single/ds-channel-estimate.bin";
fn source(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
        .canonicalize()
        .unwrap()
}
fn uri(path: &Path) -> String {
    url::Url::from_file_path(path).unwrap().to_string()
}
fn finish(file: &mut WorkbenchFileRust, upstream: &mut Model) -> Result<Value, String> {
    let deadline = Instant::now() + WATCHDOG;
    loop {
        let report = file.poll_drop(upstream)?;
        if report["pending"] != true {
            return Ok(report);
        }
        assert!(Instant::now() < deadline, "Drop worker did not settle");
        std::thread::sleep(POLL);
    }
}
#[test]
fn mixed_batch_rejects_an_incompatible_capture_without_changing_accepted_sources_or_other_tab() {
    let (mut file, mut upstream) = blank();
    let app = file.context.application.clone();
    let sibling = app.snapshot(Direction::Upstream);
    file.start_drop(
        &mut upstream,
        false,
        vec![uri(&source(PROFILE))],
        options(false),
    )
    .unwrap();
    assert_eq!(
        finish(&mut file, &mut upstream).unwrap()["members"][0]["stage"],
        "Accepted"
    );
    let root = std::env::temp_dir().join(format!("merlin-incompatible-pnm-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let bad = root.join("other modem 測定.bin");
    let mut bytes = std::fs::read(source(RX)).unwrap();
    // The DS PNM header ends with the channel and six-byte modem address.
    bytes[16] ^= 1;
    std::fs::write(&bad, &bytes).unwrap();
    file.start_drop(
        &mut upstream,
        false,
        vec![uri(&bad), uri(&source(RESPONSE)), uri(&source(RX))],
        options(false),
    )
    .unwrap();
    let result = finish(&mut file, &mut upstream).unwrap();
    let rows = result["members"].as_array().unwrap();
    assert_eq!(
        rows.iter().filter(|row| row["stage"] == "Accepted").count(),
        2,
        "{result}"
    );
    let rejected = rows.iter().find(|row| row["stage"] == "Rejected").unwrap();
    assert_eq!(rejected["file"], "other modem 測定.bin");
    assert_eq!(rejected["issue"]["field"], "cm_mac");
    assert_ne!(rejected["issue"]["accepted"], rejected["issue"]["incoming"]);
    let sections = session::saved_sections(&file.context);
    let rx = &sections["measurements"]["rxmer"][0];
    let (_, original) = crate::downstream::workbench::project_file::decode(rx).unwrap();
    assert_eq!(original, std::fs::read(source(RX)).unwrap());
    assert!(
        app.protects_input_path(&source(PROFILE)) && app.protects_input_path(&source(RESPONSE))
    );
    assert!(!app.protects_input_path(&bad));
    let before = app.snapshot(Direction::Downstream);
    file.start_drop(&mut upstream, false, vec![uri(&bad)], options(false))
        .unwrap();
    let again = finish(&mut file, &mut upstream).unwrap();
    assert_eq!(again["members"][0]["issue"]["field"], "cm_mac");
    assert_eq!(app.snapshot(Direction::Downstream), before);
    assert_eq!(app.snapshot(Direction::Upstream), sibling);
    assert!(app.active().is_none());
    std::fs::remove_file(bad).unwrap();
    std::fs::remove_dir(root).unwrap();
}
#[test]
fn cancelled_or_retargeted_batch_cannot_initialize_or_register_originals() {
    for cancel in [true, false] {
        let (mut file, mut upstream) = blank();
        let app = file.context.application.clone();
        let previous = app.snapshot(Direction::Downstream);
        file.start_drop(&mut upstream, false, vec![uri(&source(RX))], options(false))
            .unwrap();
        if cancel {
            file.dropping
                .as_ref()
                .unwrap()
                .cancel
                .store(true, Ordering::Relaxed);
            assert_eq!(finish(&mut file, &mut upstream).unwrap()["cancelled"], true);
        } else {
            app.select_direction(Direction::Upstream);
            assert!(finish(&mut file, &mut upstream)
                .unwrap_err()
                .contains("target changed"));
        }
        assert_eq!(app.snapshot(Direction::Downstream), previous);
        assert!(!app.protects_input_path(&source(RX)));
        assert!(app.active().is_none());
    }
}

#[test]
fn upstream_incompatible_drop_preserves_saved_original_and_partial_project_reopens_without_a_run() {
    use crate::shell::ReplacePermission;
    let (mut file, mut upstream) = blank();
    let app = file.context.application.clone();
    let sibling = app.snapshot(Direction::Downstream);
    app.select_direction(Direction::Upstream);
    let directory =
        std::env::temp_dir().join(format!("merlin-upstream-pnm-drop-{}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let plan: Value = serde_json::from_slice(
        &std::fs::read(source(
            "examples/measurements/upstream/measured/capture-driven.json",
        ))
        .unwrap(),
    )
    .unwrap();
    let measurement: Vec<u8> = serde_json::from_value(plan["rxmer"][0]["bytes"].clone()).unwrap();
    let original = directory.join("CMTS 測定.bin");
    std::fs::write(&original, &measurement).unwrap();
    file.start_drop(&mut upstream, true, vec![uri(&original)], Vec::new())
        .unwrap();
    assert_eq!(
        finish(&mut file, &mut upstream).unwrap()["members"][0]["stage"],
        "Accepted"
    );
    let accepted = app.snapshot(Direction::Upstream);
    assert!(accepted.dirty && upstream.start().is_err());
    file.start_drop(&mut upstream, true, vec![uri(&source(PROFILE))], Vec::new())
        .unwrap();
    let rejected = finish(&mut file, &mut upstream).unwrap();
    assert_eq!(rejected["members"][0]["issue"]["field"], "direction");
    assert_eq!(app.snapshot(Direction::Upstream), accepted);
    let destination = directory.join("portable.merlin.json");
    upstream.save_project(Some(destination.clone())).unwrap();
    let settle = |model: &mut Model| {
        let deadline = Instant::now() + WATCHDOG;
        while model.poll()["preparing"] == true {
            assert!(Instant::now() < deadline);
            std::thread::sleep(POLL);
        }
    };
    settle(&mut upstream);
    assert_eq!(upstream.project_path(), Some(destination.as_path()));
    let project = Project::from_file(&destination).unwrap();
    assert_eq!(
        project.measurements().unwrap()[0].delivery.bytes(),
        measurement
    );
    std::fs::remove_file(original).unwrap();
    upstream
        .new_project(
            app.snapshot(Direction::Upstream),
            ReplacePermission::RequireClean,
        )
        .unwrap();
    upstream
        .open_project(
            destination.clone(),
            app.snapshot(Direction::Upstream),
            ReplacePermission::RequireClean,
        )
        .unwrap();
    settle(&mut upstream);
    let reopened = upstream.state();
    assert_eq!(
        reopened["project"]["measurement_files"][0]["name"], "CMTS 測定.bin",
        "{reopened}"
    );
    assert!(upstream.start().is_err() && app.active().is_none());
    assert_eq!(app.snapshot(Direction::Downstream), sibling);
    std::fs::remove_file(destination).unwrap();
    std::fs::remove_dir(directory).unwrap();
}
