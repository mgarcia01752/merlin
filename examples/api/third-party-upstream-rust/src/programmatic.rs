// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0

//! Build an experiment from a Basic recipe, a synthetic capture request and public Rust policies.
use super::Result;
use merlin::{
    common::ExecutionPolicy,
    upstream::{
        inputs::{CaptureAssociation, CaptureSource, MeasuredExperiment, SyntheticRxmerCapture},
        BasicOfdmaConfiguration, ExperimentOptions, ReceiverObservationPolicy, Simulation,
        SoftObservationPolicy, Tap,
    },
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fs::File, io::Read, path::Path};

// Example input documents are much smaller than MERLIN's independent admission budgets.
const MAX_EXAMPLE_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MEASURED_EXPERIMENT_SCHEMA: u32 = 1;
const INITIAL_UNITY_BANK_ID: u64 = 1;

/// Describes the upstream experiment inputs read by the standalone consumer example.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Experiment {
    preset_description: String,
    timeout_ms: u64,
    source_id: u64,
    association: CaptureAssociation,
    #[serde(with = "Options")]
    options: ExperimentOptions,
    receiver_observations: Observations,
}

// serde's remote derive maps this example's run-settings input onto the native options.
/// Reads the example's execution, sample, deadline and instrument budgets.
#[derive(Deserialize)]
#[serde(remote = "ExperimentOptions", deny_unknown_fields)]
struct Options {
    execution_policy: ExecutionPolicy,
    grants: usize,
    maximum_samples: usize,
    chunk_samples: usize,
    timeout_ms: u64,
    retained_points: usize,
    retained_taps: Vec<Tap>,
}

/// Selects the maximum retained receiver frames, scalar slots and soft observations.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observations {
    maximum_frames: usize,
    maximum_scalar_slots: usize,
    soft: Option<SoftBudget>,
}

/// Limits cells and soft values retained by the example's demapper observation policy.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SoftBudget {
    maximum_cells: usize,
    maximum_words: usize,
    maximum_word_llrs: usize,
}

impl Observations {
    fn policy(&self) -> Result<ReceiverObservationPolicy> {
        let mut policy =
            ReceiverObservationPolicy::new(self.maximum_frames, self.maximum_scalar_slots)?;
        if let Some(soft) = &self.soft {
            policy = policy.with_soft_metrics(SoftObservationPolicy::new(
                soft.maximum_cells,
                soft.maximum_words,
                soft.maximum_word_llrs,
            )?);
        }
        Ok(policy)
    }
}

fn read_input(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_EXAMPLE_FILE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_EXAMPLE_FILE_BYTES {
        return Err(format!("example input exceeds limit: {}", path.display()).into());
    }
    Ok(bytes)
}

/// Admits a standalone Basic recipe, one regenerated synthetic measurement and runtime policies.
///
/// # Arguments
/// * `basic` - Basic frequency/IUC recipe alongside its experiment settings.
/// * `measurement` - Directory with the generator provenance and reference binary.
/// * `iuc` - Advertised IUC to assign to the synthetic transmitter.
///
/// # Returns
/// An idle session configured through the public native admission operations.
///
/// # Errors
/// Rejects malformed, mismatched or inadmissible inputs before execution.
pub(super) fn configure(basic: &Path, measurement: &Path, iuc: merlin::upstream::IntervalUsageCode) -> Result<Simulation> {
    let basic_configuration =
        BasicOfdmaConfiguration::from_json(&read_input(basic)?)?.with_selected_iuc(iuc)?;
    let experiment: Experiment =
        serde_json::from_slice(&read_input(&basic.with_file_name("experiment.json"))?)?;
    let mut document = basic_configuration.document().clone();
    let preset = document
        .presets
        .iter_mut()
        .find(|preset| preset.id == document.selected_preset)
        .ok_or("selected preset missing")?;
    preset.description = experiment.preset_description;
    document.simulation.timeout_ms = experiment.timeout_ms;

    // Regenerate from the public request, then independently verify the original binary identity.
    let provenance: Value =
        serde_json::from_slice(&read_input(&measurement.join("provenance.json"))?)?;
    let generated =
        SyntheticRxmerCapture::from_json(&serde_json::to_string(&provenance["request"])?)?;
    let captured = generated.capture();
    if captured.original_sha256()
        != provenance["binary_sha256"]
            .as_str()
            .ok_or("missing binary SHA-256")?
        || captured.original_bytes() != read_input(&measurement.join("synthetic-cmts-rxmer.bin"))?
    {
        return Err("generated RxMER differs from the supplied measurement".into());
    }

    let source = CaptureSource {
        id: experiment.source_id,
        bytes: captured.original_bytes().to_vec(),
    };
    let measured = json!({
        "format": "merlin.upstream.measured-experiment", "schema_version": MEASURED_EXPERIMENT_SCHEMA,
        "configuration": document, "association": experiment.association,
        "ucd_fragments": [], "rxmer": [source], "rxmer_policy": "single", "rxmer_offsets": null,
        "pre_eq_initial": null, "pre_eq_initial_id": INITIAL_UNITY_BANK_ID, "pre_eq_events": [], "probes": []
    });
    let admitted = MeasuredExperiment::from_json(&serde_json::to_vec(&measured)?)?.admit()?;
    let mut simulation = Simulation::new(ExperimentOptions::default())?;
    simulation.configure_measured(admitted)?;
    simulation.set_options(experiment.options)?;
    simulation.set_receiver_observation_policy(experiment.receiver_observations.policy()?)?;
    Ok(simulation)
}
