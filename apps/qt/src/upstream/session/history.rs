/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Off-GUI preparation of one move-only historical comparison entry.
use crate::{
    shared::worker_failure::WorkerFailure,
    shell::{Retained, RetainedBytes, RetentionBudget, RunToken},
};
use merlin::upstream::{BatchReport, IucHistoryEntry, MAX_IUC_HISTORY_BYTES};

/// Optional independent comparison result delivered alongside the normal report.
pub struct HistoryCandidate {
    pub(in crate::upstream) result: Result<Option<Retained<Box<IucHistoryEntry>>>, WorkerFailure>,
}

/// Prepares an independent projection inside the existing run worker.
pub(super) fn prepare(
    token: RunToken,
    report: &BatchReport,
    budget: &RetentionBudget,
) -> HistoryCandidate {
    HistoryCandidate {
        result: project(token, report, budget),
    }
}

fn project(
    token: RunToken,
    report: &BatchReport,
    budget: &RetentionBudget,
) -> Result<Option<Retained<Box<IucHistoryEntry>>>, WorkerFailure> {
    if !report.has_iuc_performance() {
        return Ok(None);
    }
    let reservation = budget
        .reserve(RetainedBytes(MAX_IUC_HISTORY_BYTES))
        .map_err(|_| {
            WorkerFailure::Static(
                "IUC history exceeds available session memory. The current run is still available.",
            )
        })?;
    let entry = IucHistoryEntry::from_report(token.key.session.into(), token.run.into(), report)
        .map_err(|error| {
            WorkerFailure::admit_with_fallback(
                super::super::workbench::error_text(format!(
                    "Could not retain the IUC run: {error}"
                ))
                .into(),
                budget,
                "Could not retain the IUC run.",
            )
        })?;
    Ok(Some(reservation.retain(Box::new(entry))))
}
