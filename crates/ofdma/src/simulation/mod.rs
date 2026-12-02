/*
 * Copyright 2026 MORGANA contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local crate ownership and shared DSP/FEC imports.
 */
//! Bounded frozen requests, lifecycle and source comparison outside normal RX.
mod control;
mod frame_observation;
mod grant_summary;
mod payload;
mod report;
pub(crate) mod report_retention;
mod request;
mod run;
pub use control::{ProgressSnapshot, RunControl, RunStatus};
pub use grant_summary::StreamedGrantSummary;
pub use report::{BatchReport, GrantReport, RunFailure};
pub(crate) use request::sample_duration_ns;
pub use request::{preview, ExperimentConfig, ExperimentOptions, ExperimentPreview};
pub use run::run;
pub(crate) use run::run_observed;
