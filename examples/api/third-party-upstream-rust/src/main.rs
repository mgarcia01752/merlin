// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0

//! Run one experiment through the public MERLIN API, writing structured results to stdout.
mod programmatic;

use merlin::{common::Project, upstream::Simulation};
use serde_json::{json, Value};
use std::{env, error::Error, io, path::Path};

/// Returns a consumer example value or the public API, parsing or file error encountered.
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn configured_session() -> Result<Simulation> {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    match arguments.as_slice() {
        [mode, project] if mode == "saved" => {
            Ok(Project::from_file(Path::new(project))?.upstream_simulation()?)
        }
        [mode, basic, measurement, iuc] if mode == "programmatic" => {
            let iuc = iuc.to_str().ok_or("IUC must be an integer")?.parse()?;
            programmatic::configure(Path::new(basic), Path::new(measurement), iuc)
        }
        _ => Err("usage: merlin-upstream-consumer saved PROJECT | programmatic BASIC_RECIPE MEASUREMENT_DIRECTORY IUC".into()),
    }
}

fn main() -> Result<()> {
    let mut simulation = configured_session()?;
    let execution_plan = simulation.execution_plan(simulation.options().execution_policy)?;
    let receiver_observations = simulation.receiver_observation_policy().info();
    let report = simulation.run()?;
    // Receiver observations may be absent when execution ends before the first received grant.
    let performance = if report.has_iuc_performance() {
        Some(report.iuc_performance(0, 0)?)
    } else {
        None
    };
    let provenance: Option<Value> = report
        .measurement_provenance_json
        .as_deref()
        .map(serde_json::from_str)
        .transpose()?;
    let output = json!({
        "configuration": simulation.document(),
        "options": report.options,
        "receiver_observations": receiver_observations,
        "execution_plan": execution_plan,
        "execution": report.execution,
        "performance": performance,
        "measurement_provenance": provenance,
        "status": report.status,
        "verification": report.verification()?,
    });
    serde_json::to_writer(io::stdout().lock(), &output)?;
    Ok(())
}
