/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Export the actual CMTS receiver results of the two ideal workbench configurations.
use docsis_ofdma::api::Simulation;
use std::io;

const IDEAL_25_KHZ: &[u8] =
    include_bytes!("../../../examples/workbench/upstream/ideal-25khz/configuration.json");
const IDEAL_50_KHZ: &[u8] =
    include_bytes!("../../../examples/workbench/upstream/ideal-50khz/configuration.json");

/// Runs both configurations and writes their full physical carrier projections to stdout.
///
/// # Returns
/// Unit after serializing the two read-only performance snapshots in spacing order.
///
/// # Errors
/// Propagates admission, simulation, receiver projection and JSON output errors.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut snapshots = Vec::new();
    for configuration in [IDEAL_25_KHZ, IDEAL_50_KHZ] {
        let mut simulation = Simulation::new(Default::default())?;
        simulation.configure_json(configuration)?;
        let report = simulation.run()?;
        snapshots.push(report.iuc_performance(0, 0)?);
    }
    serde_json::to_writer(io::stdout().lock(), &snapshots)?;
    Ok(())
}
