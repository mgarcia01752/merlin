/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Actual CLI processes against independently authored Basic and canonical admission controls.
use merlin::upstream::{BasicOfdmaConfiguration, ExperimentOptions, Simulation};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn vectors() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/development/features/simplified-ofdma/vectors")
}

fn invoke(operation: &str, input: &Path, output: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ofdm-fec"))
        .args(["upstream", operation, "--input"])
        .arg(input)
        .arg("--output")
        .arg(output)
        .args(extra)
        .env_remove("RUST_LOG")
        .output()
        .unwrap()
}

fn document(result: Output, output: &Path) -> Value {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stdout.is_empty());
    serde_json::from_slice(&fs::read(output).unwrap()).unwrap()
}

#[test]
fn both_basic_builds_inspect_unscheduled_iucs_and_run_the_reference_waveforms() {
    // Source-bit totals are independent M2 native canonical controls, not inferred from Basic input.
    for (spacing, source_bits) in [(25, 46_728), (50, 21_840)] {
        let temp = tempfile::tempdir().unwrap();
        let input = temp.path().join("renamed.input");
        fs::copy(vectors().join(format!("mixed-{spacing}khz.json")), &input).unwrap();
        let bytes = fs::read(&input).unwrap();
        let canonical = fs::read(vectors().join(format!("canonical-{spacing}khz.json"))).unwrap();
        let control: Value = serde_json::from_slice(&canonical).unwrap();
        let path = temp.path().join("canonical.json");
        assert_eq!(
            document(invoke("build", &input, &path, &[]), &path),
            control
        );
        assert!(!invoke("build", &input, &path, &[]).status.success());
        let inspection = temp.path().join("inspection.json");
        let info = document(
            invoke("inspect-profile", &input, &inspection, &["--iuc", "13"]),
            &inspection,
        );
        assert_eq!(info["iuc"], 13);
        assert_eq!(info["selected_iuc"], 5);
        assert_eq!(info["groups"].as_array().unwrap().len(), 1);
        let preview = temp.path().join("preview.json");
        let plan = document(invoke("preview", &input, &preview, &[]), &preview);
        assert_eq!(plan["source_bits"], source_bits);
        assert!(plan.get("generated_source_bits").is_none());
        let run = temp.path().join("report.json");
        let report = document(invoke("run", &input, &run, &[]), &run);
        // Compare the CLI Basic route with the separate, hand-authored canonical input.
        // Canonical v1 omits passive receiver budgets, so apply the recipe's native policy.
        let mut direct = Simulation::new(ExperimentOptions::default()).unwrap();
        direct.configure_json(&canonical).unwrap();
        direct
            .set_receiver_observation_policy(
                BasicOfdmaConfiguration::from_json(&bytes)
                    .unwrap()
                    .receiver_observation_policy(),
            )
            .unwrap();
        let reference = serde_json::to_value(direct.run().unwrap()).unwrap();
        for key in [
            "configuration",
            "options",
            "planned",
            "ber",
            "status",
            "measurement_provenance_json",
        ] {
            assert_eq!(report[key], reference[key], "{key} at {spacing} kHz");
        }
        let observed_grants = report["grants"].as_array().unwrap();
        let reference_grants = reference["grants"].as_array().unwrap();
        assert_eq!(observed_grants.len(), reference_grants.len());
        for (observed, expected) in observed_grants.iter().zip(reference_grants) {
            assert_eq!(observed["words"], expected["words"]);
        }
        assert_eq!(report["reference_recovered"], true);
        assert_eq!(report["compared_source_bits"], source_bits);
        assert_eq!(report["bit_errors"], 0);
        assert_eq!(fs::read(input).unwrap(), bytes);
    }
}

#[test]
fn bad_basic_input_returns_one_structured_diagnostic_and_preserves_destinations() {
    let input = vectors().join("mixed-50khz.json");
    let mut value: Value = serde_json::from_slice(&fs::read(input).unwrap()).unwrap();
    // One Hz outside the supplied vector's exact carrier-center raster.
    let upper = value["channel"]["upper_frequency_hz"].as_u64().unwrap();
    value["channel"]["upper_frequency_hz"] = (upper + 1).into();
    let temp = tempfile::tempdir().unwrap();
    let input = temp.path().join("config");
    fs::write(&input, serde_json::to_vec(&value).unwrap()).unwrap();
    let output = temp.path().join("out");
    for (name, flags) in [
        ("build", &[][..]),
        ("preview", &[][..]),
        ("run", &[][..]),
        ("inspect-profile", &["--iuc", "13"][..]),
    ] {
        let result = invoke(name, &input, &output, flags);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        let diagnostic: Value = serde_json::from_slice(&result.stderr).unwrap();
        assert_eq!(diagnostic["field"], "geometry.raster");
        assert_eq!(diagnostic["pointer"], "/channel/upper_frequency_hz");
        assert_eq!(diagnostic["category"], "InvalidInput");
        assert!(!output.exists());
    }
    for (name, flags) in [
        ("build", &["--iuc", "13"][..]),
        ("inspect-profile", &[][..]),
        ("inspect-profile", &["--iuc", "-1"][..]),
        ("inspect-profile", &["--iuc", "5", "--iuc", "13"][..]),
    ] {
        assert!(!invoke(name, &input, &output, flags).status.success());
        assert!(!output.exists());
    }
}

#[test]
fn known_basic_identity_preserves_size_and_duplicate_diagnostics_in_preview() {
    let temp = tempfile::tempdir().unwrap();
    let input = temp.path().join("configuration");
    let output = temp.path().join("out");
    let source = fs::read_to_string(vectors().join("mixed-50khz.json")).unwrap();
    let controls: Value =
        serde_json::from_slice(&fs::read(vectors().join("expectations.json")).unwrap()).unwrap();
    for case in controls["raw_bytes_negative_both_spacings"]
        .as_array()
        .unwrap()
    {
        match case["id"].as_str().unwrap() {
            "oversize" => {
                let mut padded = source.as_bytes().to_vec();
                padded.resize(
                    usize::try_from(case["value"].as_u64().unwrap()).unwrap(),
                    b' ',
                );
                fs::write(&input, padded).unwrap();
            }
            "duplicate-key" => {
                let member = case["utf8"].as_str().unwrap();
                fs::write(&input, source.replacen('{', &format!("{{{member}"), 1)).unwrap();
            }
            id => panic!("unhandled raw control {id}"),
        }
        let failed = invoke("preview", &input, &output, &[]);
        assert!(!failed.status.success());
        let diagnostic: Value = serde_json::from_slice(&failed.stderr).unwrap();
        for key in ["category", "field", "pointer"] {
            assert_eq!(diagnostic[key], case["expected"][key]);
        }
        assert!(!output.exists());
    }
}
