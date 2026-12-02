/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Finite presentation of original public progress, verification and FEC summaries.
use super::{error_text, Model};
pub(super) use crate::shared::presentation::comparison::ber_label;
use crate::shared::presentation::comparison::{bars, metrics};
use crate::shell::RunToken;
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
        let (status, elapsed, activity) = if let Some((_, progress)) = progress {
            (
                format!(
                    "Upstream {:?} · {} grants completed · {} bits compared",
                    progress.status, progress.completed_grants, progress.compared_bits
                ),
                format!("Active elapsed: {} ms", progress.elapsed_ms),
                format!(
                    "{} emitted samples; {} independently compared source bits.",
                    progress.emitted_samples, progress.compared_bits
                ),
            )
        } else if self.pending.is_some() {
            (
                "Preparing upstream work".into(),
                String::new(),
                String::new(),
            )
        } else if let Some((_, report)) = &self.report {
            (
                format!("Upstream {:?}", report.value().status),
                format!("Active elapsed: {} ms", report.value().elapsed_ms),
                "Inspect PRBS-RX for actual recovery and incomplete coverage.".into(),
            )
        } else {
            (
                if self.current() {
                    "Upstream configuration ready"
                } else {
                    "No accepted upstream configuration"
                }
                .into(),
                String::new(),
                String::new(),
            )
        };
        let (mut verification, block) = match &self.report {
            Some((token, report)) => report_presentation(
                report.value(),
                &token.run.to_string(),
                self.pending.is_some() || progress.is_some_and(|(active, _)| active != token),
            ),
            None => (
                json!({"summary":"No actual upstream report is available. Comparison and codeword outcomes remain unavailable.","rows":[]}),
                json!({"status":if self.current(){"pending"}else{"attention"},
                    "reason":if self.current(){"Awaiting actual upstream results; Start runs independent source verification."}else{"Accept an upstream configuration before running independent source verification."}}),
            ),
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

// Maximum number of original started grant identities drawn in one error chart.
const MAX_VERIFICATION_GRANT_BARS: usize = 64;

/// Renders one original immutable report through its validated public observations.
/// # Arguments
/// * `report` - Existing charged report; no payload or sample arrays are copied.
/// * `run` - Original opaque run identity retained as text.
/// * `previous` - This report belongs to an older operation; its origin is explicit.
/// # Returns
/// A finite detail object and configuration-block indicator. Query errors are
/// unavailable diagnostics, never a fabricated zero or successful recovery.
fn report_presentation(report: &BatchReport, run: &str, previous: bool) -> (Value, Value) {
    let observations = report
        .verification()
        .and_then(|verification| report.fec_summary().map(|fec| (verification, fec)));
    let (verification, fec) = match observations {
        Ok(values) => values,
        Err(error) => {
            return (
                json!({"summary":error_text(error.to_string()),"rows":[]}),
                json!({"status":"error","reason":"Actual report verification is unavailable."}),
            );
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
    let status = if report.status == RunStatus::Failed {
        "error"
    } else if verification.reference_recovered && !previous {
        "complete"
    } else {
        "attention"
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
    let omitted = report
        .grants
        .len()
        .saturating_sub(MAX_VERIFICATION_GRANT_BARS);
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
    (
        json!({"summary":summary,"rows":rows,
            "origin":origin,"origin_label":format!("{origin} · Run {run} · {:?}",verification.status),"run":run,
            "lifecycle":format!("{:?}",verification.status),
            "metrics":metrics(verification.compared_source_bits as u64,verification.bit_errors as u64,
                verification.ber,"Completed grants",verification.completed_grants as u64),
            "recovery":recovery,"word_errors":errors,"recovery_heading":"Generated source bits",
            "error_heading":"Bit errors by grant","error_axis":"Original grant ID",
            "recovery_scope":"All actually generated source bits in this batch.",
            "error_scope":format!("First {MAX_VERIFICATION_GRANT_BARS} started grants. Omitted grants: {omitted}. Without compared bits: {skipped}.")}),
        json!({"status":status,"reason":summary}),
    )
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
