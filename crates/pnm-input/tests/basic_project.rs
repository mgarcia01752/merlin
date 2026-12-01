/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Basic lineage, independent canonical regeneration, effective policies and legacy routing.
use docsis_ofdma::api::{BasicOfdmaConfiguration, ReceiverObservationPolicy, Simulation};
use pnm_input::project::Project;
use serde_json::Value;
use sha2::{Digest, Sha256};

const RECIPE: &[u8] =
    include_bytes!("../../../docs/development/features/simplified-ofdma/vectors/mixed-50khz.json");

fn session() -> Simulation {
    let mut simulation = Simulation::new(Default::default()).unwrap();
    simulation
        .configure_basic(BasicOfdmaConfiguration::from_json(RECIPE).unwrap())
        .unwrap();
    simulation
}

fn wire(simulation: &Simulation) -> Value {
    let project = Project::from_upstream_basic(simulation).unwrap();
    serde_json::from_slice(project.original_document()).unwrap()
}

#[test]
fn advanced_edit_and_independent_observation_overrides_round_trip_and_recover() {
    let mut simulation = session();
    let original = wire(&simulation);
    let mut current = simulation.document().unwrap().clone();
    current.simulation.source_seed += 1;
    let mut options = simulation.options().clone();
    options.chunk_samples -= 1;
    let observations = ReceiverObservationPolicy::default();
    simulation
        .configure_basic_edit(current, options.clone(), observations)
        .unwrap();
    let saved = Project::from_upstream_basic(&simulation).unwrap();
    let edited: Value = serde_json::from_str(&saved.to_json().unwrap()).unwrap();
    assert_eq!(
        edited["schema_version"],
        pnm_input::common::constants::BASIC_PROJECT_SCHEMA_VERSION
    );
    for key in [
        "basic_document",
        "basic_sha256",
        "generated_document",
        "generated_sha256",
        "template",
    ] {
        assert_eq!(
            edited["contents"]["input"][key],
            original["contents"]["input"][key]
        );
    }
    assert_ne!(
        edited["contents"]["input"]["document_sha256"],
        original["contents"]["input"]["document_sha256"]
    );
    assert_ne!(
        edited["contents"]["receiver_observations"],
        original["contents"]["receiver_observations"]
    );
    let mut restored = saved.upstream_simulation().unwrap();
    assert_eq!(restored.basic_source().unwrap().original_bytes(), RECIPE);
    assert_eq!(restored.receiver_observation_policy(), observations);
    assert_eq!(restored.options(), &options);
    assert_eq!(wire(&restored), edited);
    let result = restored.run().unwrap();
    assert!(result.reference_recovered);
    assert_eq!(result.bit_errors, 0);
}

#[test]
fn regenerated_base_rejects_inconsistent_state_and_preserves_equivalent_source_spelling() {
    let mut value = wire(&session());
    let input = &mut value["contents"]["input"];
    for (doc, hash) in [
        ("basic_document", "basic_sha256"),
        ("generated_document", "generated_sha256"),
        ("document", "document_sha256"),
    ] {
        let text = format!(" {}\n", input[doc].as_str().unwrap());
        input[hash] = format!("{:x}", Sha256::digest(text.as_bytes())).into();
        input[doc] = text.into();
    }
    let project = Project::from_bytes(&serde_json::to_vec(&value).unwrap()).unwrap();
    let info = Project::collection_info(&[&project]).unwrap();
    let stored = &value["contents"]["input"];
    let sum: usize = ["basic_document", "generated_document", "document"]
        .iter()
        .map(|k| stored[k].as_str().unwrap().len())
        .sum();
    assert_eq!(info.original_input_bytes, sum);
    assert_eq!(wire(&project.upstream_simulation().unwrap()), value);
    let input = &mut value["contents"]["input"];
    let mut changed: Value =
        serde_json::from_str(input["generated_document"].as_str().unwrap()).unwrap();
    changed["simulation"]["source_seed"] = 2.into();
    let text = serde_json::to_string(&changed).unwrap();
    input["generated_sha256"] = format!("{:x}", Sha256::digest(text.as_bytes())).into();
    input["generated_document"] = text.into();
    assert!(Project::from_bytes(&serde_json::to_vec(&value).unwrap()).is_err());
}

#[test]
fn version_direction_template_hash_and_unknown_fields_are_checked() {
    let valid = wire(&session());
    for (path, invalid) in [
        ("/schema_version", 3.into()),
        ("/schema_version", 5.into()),
        ("/direction", "downstream".into()),
        ("/contents/input/template", "unavailable".into()),
        ("/contents/input/basic_sha256", "invalid".into()),
        ("/contents/input/generated_sha256", "invalid".into()),
        ("/contents/input/document_sha256", "invalid".into()),
    ] {
        let mut changed = valid.clone();
        *changed.pointer_mut(path).unwrap() = invalid;
        assert!(
            Project::from_bytes(&serde_json::to_vec(&changed).unwrap()).is_err(),
            "{path}"
        );
    }
    let mut changed = valid.clone();
    changed["contents"]["input"]["unused_key"] = true.into();
    assert!(Project::from_bytes(&serde_json::to_vec(&changed).unwrap()).is_err());
    let mut session = session();
    let document = session.document().unwrap().clone();
    let mut invalid = session.options().clone();
    invalid.maximum_samples = 0;
    let observations = session.receiver_observation_policy();
    assert!(session
        .configure_basic_edit(document.clone(), invalid, observations)
        .is_err());
    assert_eq!(wire(&session), valid);
    session.configure_document(document).unwrap();
    assert!(session.basic_source().is_none());
    assert!(Project::from_upstream_basic(&session).is_err());
}

#[test]
fn every_embedded_basic_document_obeys_the_source_byte_ceiling() {
    use pnm_input::common::constants::MAX_EMBEDDED_BYTES;
    let valid = wire(&session());
    for field in ["basic_document", "generated_document", "document"] {
        let mut value = valid.clone();
        value["contents"]["input"][field] = " ".repeat(MAX_EMBEDDED_BYTES + 1).into();
        let error = Project::from_bytes(&serde_json::to_vec(&value).unwrap())
            .err()
            .expect("the first byte above the admitted limit must fail");
        assert!(
            error.to_string().contains("byte budget"),
            "{field}: {error}"
        );
    }
}

#[test]
fn receiver_policy_only_round_trip_keeps_both_canonical_records_exact() {
    let mut source = session();
    let base = wire(&source);
    let policy = ReceiverObservationPolicy::default();
    assert_ne!(source.receiver_observation_policy(), policy);
    source.set_receiver_observation_policy(policy).unwrap();
    let effective = wire(&source);
    assert_eq!(effective["contents"]["input"], base["contents"]["input"]);
    assert_eq!(
        effective["contents"]["options"],
        base["contents"]["options"]
    );
    let reopened = Project::from_bytes(&serde_json::to_vec(&effective).unwrap())
        .unwrap()
        .upstream_simulation()
        .unwrap();
    assert_eq!(reopened.receiver_observation_policy(), policy);
    assert_eq!(wire(&reopened), effective);
}
