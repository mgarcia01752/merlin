/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Public pair admission against actual self-contained Workbench originals.
use pnm_input::project::{CombinedProject, Project, ProjectDirection};
use serde_json::{json, Value};
use std::sync::Arc;

const EXAMPLE: &[u8] =
    include_bytes!("../../../examples/workbench/combined/ds-us-full-workbench.merlin.json");
const DOWN: &[u8] =
    include_bytes!("../../../examples/workbench/downstream/single/payload-1500-bytes.merlin.json");
const MASTER25: &[u8] = include_bytes!(
    "../../../examples/workbench/upstream/full-width-iuc-performance/25khz/master.merlin.json"
);
const MASTER50: &[u8] = include_bytes!(
    "../../../examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json"
);

#[test]
fn preserves_both_originals_and_content_identities() {
    let pair = CombinedProject::from_bytes(EXAMPLE).unwrap();
    let ds = pair.component(ProjectDirection::Downstream);
    let us = pair.component(ProjectDirection::Upstream);
    assert_eq!(ds.original_document(), DOWN);
    assert_eq!(us.original_document(), MASTER50);
    assert_eq!(pair.info().serialized_bytes, DOWN.len() + MASTER50.len());
    assert_eq!(
        CombinedProject::from_bytes(pair.to_json().unwrap().as_bytes())
            .unwrap()
            .identity(),
        pair.identity()
    );
    assert!(CombinedProject::new(us.clone(), ds.clone()).is_err());
    assert!(CombinedProject::new(ds.clone(), ds.clone()).is_err());
    let alternate =
        CombinedProject::new(ds, Arc::new(Project::from_bytes(MASTER25).unwrap())).unwrap();
    assert_ne!(pair.identity(), alternate.identity());
    assert_eq!(
        alternate
            .component(ProjectDirection::Upstream)
            .original_document(),
        MASTER25
    );
    assert!(Project::from_bytes(EXAMPLE).is_err());
}
#[test]
fn malformed_members_and_unsupported_or_ambiguous_envelopes_are_rejected() {
    let original: Value = serde_json::from_slice(EXAMPLE).unwrap();
    for (key, value) in [
        ("schema_version", json!(4)),
        ("project_type", json!("upstream")),
        ("unexpected", json!(true)),
    ] {
        let mut wire = original.clone();
        wire[key] = value;
        assert!(CombinedProject::from_bytes(&serde_json::to_vec(&wire).unwrap()).is_err());
    }
    for key in ["upstream", "downstream"] {
        let mut wire = original.clone();
        wire["projects"].as_object_mut().unwrap().remove(key);
        assert!(CombinedProject::from_bytes(&serde_json::to_vec(&wire).unwrap()).is_err());
        wire["projects"][key] = json!("{}");
        assert!(CombinedProject::from_bytes(&serde_json::to_vec(&wire).unwrap()).is_err());
    }
    let duplicated = String::from_utf8(EXAMPLE.to_vec()).unwrap().replacen(
        "\"upstream\":",
        "\"upstream\":\"\",\"upstream\":",
        1,
    );
    assert!(CombinedProject::from_bytes(duplicated.as_bytes()).is_err());
}

#[test]
fn independent_closed_loops_use_exact_payload_and_measured_reference() {
    use docsis_ofdm_fec::api::FullLoopControl;
    let pair = CombinedProject::from_bytes(EXAMPLE).unwrap();
    let plan = pair
        .component(ProjectDirection::Downstream)
        .downstream_plan()
        .unwrap();
    let result = plan
        .request(0)
        .unwrap()
        .run(&FullLoopControl::new())
        .unwrap();
    let report = serde_json::to_value(result.report()).unwrap();
    assert_eq!(report["summary"]["comparison"]["bits_tested"], 1500 * 8);
    let mut simulation = pair
        .component(ProjectDirection::Upstream)
        .upstream_simulation()
        .unwrap();
    let run = simulation.run().unwrap();
    let observed = serde_json::to_value(run.iuc_performance(0, 1).unwrap()).unwrap();
    assert_eq!(observed["iuc"], 9);
    assert_eq!(
        observed["verification"]["compared_source_bits"],
        1024 * 1024 * 8
    );
    assert_eq!(observed["verification"]["bit_errors"], 185_777);
    assert_eq!(observed["fec"]["ufec"], 648);
}

#[test]
fn sparse_oversized_transport_is_rejected_before_reading_its_body() {
    use pnm_input::common::constants::MAX_PROJECT_COLLECTION_BYTES;
    let file = tempfile::NamedTempFile::new().unwrap();
    file.as_file()
        .set_len(MAX_PROJECT_COLLECTION_BYTES as u64 + 1)
        .unwrap();
    assert!(CombinedProject::from_file(file.path()).is_err());
}
