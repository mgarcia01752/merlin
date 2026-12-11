/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Finite presentation of original public progress, verification and FEC summaries.
use super::{error_text, Model, Pending};
pub(super) use crate::shared::presentation::comparison::ber_label;
use crate::shared::presentation::comparison::{bars, metrics};
use crate::shared::presentation::execution::elapsed_clock;
use crate::shell::{DispatchPhase, RunToken};
use merlin::upstream::{BatchReport, ProgressSnapshot, RunStatus};
use serde_json::{json, Value};

impl Model {
    /// Projects actual execution scalars independently of idle configuration access.
    /// # Arguments
    /// * `progress` - Current original run token and public snapshot, absent outside execution.
    /// # Returns
    /// Transient display strings and bounded verification rows. Existing QML owners
    /// must admit persistent copies. Previous reports retain their original run label;
    /// inspection never generates source, decodes data or claims recovery from parity.
    pub(super) fn execution_presentation(
        &self,
        progress: Option<&(RunToken, ProgressSnapshot)>,
    ) -> Value {
        let preparing_run = matches!(self.pending, Some(Pending::Run { .. }));
        let (status, elapsed, activity) = if let Some((token, progress)) = progress {
            let stopping = self
                .application
                .active()
                .is_some_and(|run| run.token == *token && run.phase == DispatchPhase::Cancelling);
            (
                if stopping {
                    "Stopping upstream"
                } else {
                    lifecycle_label(progress.status)
                },
                format!("Elapsed {}", elapsed_clock(progress.elapsed_ms)),
                // Keep each label with its count when the footer wraps.
                format!(
                    "Grants:\u{a0}{}\nEmitted\u{a0}samples:\u{a0}{} ·\u{a0}Compared\u{a0}bits:\u{a0}{}",
                    progress.completed_grants, progress.emitted_samples, progress.compared_bits
                ),
            )
        } else if preparing_run {
            (
                if self.preparation_cancelled {
                    "Stopping upstream"
                } else {
                    "Starting upstream"
                },
                String::new(),
                String::new(),
            )
        } else if self.pending.is_some() {
            ("Preparing upstream work", String::new(), String::new())
        } else if self.last_dispatched_run.is_some_and(|token| {
            Some(token.key) == self.key
                && self
                    .report
                    .as_ref()
                    .is_none_or(|(owner, _)| *owner != token)
        }) {
            ("Upstream simulation stopped", String::new(), String::new())
        } else if let Some((_, report)) = &self.report {
            (
                lifecycle_label(report.value().status),
                format!("Elapsed {}", elapsed_clock(report.value().elapsed_ms)),
                String::new(),
            )
        } else {
            (
                if self.current() {
                    "Upstream ready"
                } else if self.drop_originals.is_some() {
                    "Measurements available · Supply a channel configuration and grants to run"
                } else {
                    "Configure upstream"
                },
                String::new(),
                String::new(),
            )
        };
        let status = if let Some(active) = self
            .batch_queue
            .as_ref()
            .filter(|q| q.selection.mask.count_ones() > 1)
        {
            let dispatched = active.selection.mask & !active.remaining;
            let current = dispatched.ilog2();
            format!(
                "{status} · IUC {current} ({}/{})",
                dispatched.count_ones(),
                active.selection.mask.count_ones()
            )
        } else {
            status.to_owned()
        };
        let mut verification = match &self.report {
            Some((token, report)) => report_presentation(
                report.value(),
                &token.run.to_string(),
                preparing_run || self.last_dispatched_run != Some(*token),
            ),
            None => {
                json!({"summary":"No actual upstream report is available. Comparison and codeword outcomes remain unavailable.","rows":[]})
            }
        };
        let block = if self.current() {
            json!({"status":"complete","reason":"Automatic independent source comparison enabled."})
        } else {
            json!({"status":"attention","reason":"Accept an upstream configuration to enable independent source comparison."})
        };
        verification["active_lifecycle"] = match progress {
            Some((_, snapshot)) => format!("{:?}", snapshot.status).into(),
            None if self.pending.is_some() => "Preparing upstream work".into(),
            None => Value::Null,
        };
        json!({"status":status,"elapsed":elapsed,"activity":activity,
            "verification":verification,"verification_block":block})
    }
}

/// Returns the short desktop lifecycle label for an actual backend state.
fn lifecycle_label(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Starting upstream",
        RunStatus::Running => "Upstream running",
        RunStatus::Paused => "Upstream paused",
        RunStatus::Completed => "Upstream completed",
        RunStatus::Cancelled => "Upstream cancelled",
        RunStatus::TimeLimit => "Upstream time limit reached",
        RunStatus::Failed => "Upstream simulation stopped",
    }
}

// Maximum number of original started grant identities drawn in one error chart.
const MAX_VERIFICATION_GRANT_BARS: usize = 64;

/// Renders one original immutable report through its validated public observations.
/// # Arguments
/// * `report` - Existing charged report; no payload or sample arrays are copied.
/// * `run` - Original opaque run identity retained as text.
/// * `previous` - This report belongs to an older operation; its origin is explicit.
/// # Returns
/// A finite detail object. Query errors are
/// unavailable diagnostics, never a fabricated zero or successful recovery.
fn report_presentation(report: &BatchReport, run: &str, previous: bool) -> Value {
    let observations = report
        .verification()
        .and_then(|verification| report.fec_summary().map(|fec| (verification, fec)));
    let (verification, fec) = match observations {
        Ok(values) => values,
        Err(error) => {
            return json!({"summary":error_text(error.to_string()),"rows":[]});
        }
    };
    let mut rows = vec![
        row("Run", run),
        row("Lifecycle", format!("{:?}", verification.status)),
        row(
            "Source",
            "Continuous PRBS15 · independent recovered-source comparison",
        ),
        row("PRBS15 source seed", verification.source_seed),
        row(
            "Full reference recovery",
            if verification.reference_recovered {
                "Verified"
            } else {
                "Not verified"
            },
        ),
        row("Planned source bits", verification.planned_source_bits),
        row("Generated source bits", verification.generated_source_bits),
        row("Compared source bits", verification.compared_source_bits),
        row(
            "Unverified generated bits",
            verification.unverified_source_bits,
        ),
        row("Bit errors", verification.bit_errors),
        row("BER", ber_label(verification.ber)),
        row(
            "Completed / planned grants",
            format!(
                "{} / {}",
                verification.completed_grants, verification.planned_grants
            ),
        ),
        row("Not-started grants", verification.not_started_grants),
        row(
            "Completed / pending codewords",
            format!(
                "{} / {}",
                verification.completed_codewords, verification.pending_codewords
            ),
        ),
        row(
            "Converged / nonconverged codewords",
            format!("{} / {}", fec.converged_words, fec.nonconverged_words),
        ),
        row(
            "Parity / shortening / fill failures",
            format!(
                "{} / {} / {}",
                fec.parity_invalid_words, fec.shortening_invalid_words, fec.fill_invalid_words
            ),
        ),
        row("Missing symbols", verification.missing_symbols),
        row("Active elapsed (ms)", report.elapsed_ms),
    ];
    if let Some(failure) = &report.failure {
        rows.push(row("Failure category", failure.category));
        if let Some(field) = failure.field {
            rows.push(row("Failure field", field));
        }
        rows.push(row("Failure diagnostic", error_text(&failure.diagnostic)));
    }
    let summary = if previous {
        "Retained previous report while another upstream operation is active. Its original run identity and coverage are shown."
    } else if verification.reference_recovered {
        "Actual independent source, FEC, fill and full-coverage verification succeeded."
    } else {
        "Actual retained report: full reference recovery is not verified. Lifecycle completion alone does not establish recovery."
    };
    let recovery = bars(vec![
        (
            "Compared".into(),
            verification.compared_source_bits as u64,
            false,
        ),
        (
            "Unverified".into(),
            verification.unverified_source_bits as u64,
            true,
        ),
    ]);
    let viewed = report.grants.iter().take(MAX_VERIFICATION_GRANT_BARS);
    let skipped = viewed
        .clone()
        .filter(|grant| grant.compared_bits == 0)
        .count();
    let shown = viewed.len();
    let omitted = verification.started_grants.saturating_sub(shown);
    let errors = bars(
        viewed
            .filter(|grant| grant.compared_bits > 0)
            .map(|grant| {
                (
                    grant.identity.grant.to_string(),
                    grant.bit_errors as u64,
                    grant.bit_errors > 0,
                )
            })
            .collect(),
    );
    let origin = if previous {
        "Previous report"
    } else {
        "Current report"
    };
    json!({"summary":summary,"rows":rows,
            "origin":origin,"origin_label":format!("{origin} · Run {run} · {:?}",verification.status),"run":run,
            "lifecycle":format!("{:?}",verification.status),
            "metrics":metrics(verification.compared_source_bits as u64,verification.bit_errors as u64,
                verification.ber,"Completed grants",verification.completed_grants as u64),
            "recovery":recovery,"word_errors":errors,"recovery_heading":"Generated source bits",
            "error_heading":"Bit errors by grant","error_axis":"Original grant ID",
            "recovery_scope":"All actually generated source bits in this batch.",
            "error_scope":format!("Showing the first {shown} started grants. Omitted grants: {omitted}. Without compared bits: {skipped}.")})
}

/// Builds one finite display row without changing its original value.
/// # Arguments
/// * `label` - Compiled presentation label.
/// * `value` - Original scalar or already bounded diagnostic.
/// # Returns
/// Exact display strings; wide integer counters never pass through JavaScript numbers.
fn row(label: &str, value: impl ToString) -> Value {
    json!({"label":label,"value":value.to_string()})
}

#[cfg(test)]
mod tests;
