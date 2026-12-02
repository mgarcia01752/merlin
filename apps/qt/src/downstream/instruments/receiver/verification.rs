/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Bounded presentation coordinates for independent recovered-data comparisons.
use crate::downstream::common::constants::MAX_VERIFICATION_WORD_BARS;
use crate::downstream::simulation::closed_loop::ResultData;
use crate::shared::presentation::comparison::{bars, metrics};
use merlin::downstream::ChannelJobStatus;
use serde_json::{json, Value};

/// Formats recovery totals and actual per-word errors without deriving a time history.
///
/// # Arguments
/// * `result` - Original completed or partial result, including its accepted source identity.
///
/// # Returns
/// Two normalized count charts, at most 64 word bars and an explicit omitted count.
/// Zero bars remain zero; unavailable comparisons are marked rather than fabricated.
pub(super) fn charts(result: &ResultData) -> Value {
    let job = &result.job;
    let backend = result.backend();
    let source = &backend.inputs().source;
    let totals = backend.fec_recovery();
    let comparison = &job.summary.comparison;
    let recovery = bars(vec![
        ("Recovered".into(), job.summary.recovered_payloads, false),
        (
            "Unrecovered".into(),
            job.unrecovered_generated_payloads,
            true,
        ),
    ]);
    let words = bars(
        job.retained_words
            .iter()
            .take(MAX_VERIFICATION_WORD_BARS)
            .filter(|word| word.comparison.bits_tested > 0)
            .map(|word| {
                (
                    word.receive_sequence.to_string(),
                    word.comparison.bit_errors,
                    word.comparison.bit_errors > 0,
                )
            })
            .collect(),
    );
    let skipped = job
        .retained_words
        .iter()
        .take(MAX_VERIFICATION_WORD_BARS)
        .filter(|word| word.comparison.bits_tested == 0)
        .count();
    let omitted = job.omitted_word_details.saturating_add(
        job.retained_words
            .len()
            .saturating_sub(MAX_VERIFICATION_WORD_BARS) as u64,
    );
    let file = job.summary.file_source.as_ref();
    let counts = backend.execution_progress();
    let source_label = match file {
        Some(file) => format!(
            "File: {} · {} original bytes",
            source
                .name()
                .filter(|name| !name.is_empty())
                .unwrap_or("Unnamed"),
            file.original_bytes
        ),
        None if counts.requested_bits.is_some() => {
            format!("PRBS15 · seed {}", job.summary.prbs_seed)
        }
        None => format!("Continuous PRBS15 · seed {}", job.summary.prbs_seed),
    };
    let coverage = if job.status != ChannelJobStatus::Complete {
        "Partial run"
    } else if comparison.bits_tested == 0 {
        "No compared bits"
    } else if totals.generated == totals.recovered
        && comparison.bit_errors == 0
        && counts.requested_bits.is_none_or(|requested| {
            counts.compared_bits == Some(requested) && counts.untransmitted_bits == Some(0)
        })
        && file.is_none_or(|file| file.fully_compared)
    {
        "All generated payloads matched"
    } else {
        "Full recovery unverified"
    };
    let mut rows = vec![
        json!({"label":"Original source","value":source_label}),
        json!({"label":"Decoder-rejected payloads","value":totals.rejected.to_string()}),
        json!({"label":"Accepted payloads with source mismatch","value":totals.mismatched.to_string()}),
        json!({"label":"Independent recovery","value":coverage}),
    ];
    if counts.requested_bits.is_some() {
        for (label, count) in [
            ("Requested payload bits", counts.requested_bits),
            ("Generated source bits", counts.generated_bits),
            ("Transmitted source bits", counts.transmitted_bits),
            ("Recovered source bits", counts.recovered_bits),
            ("Independently compared bits", counts.compared_bits),
            ("Untransmitted source bits", counts.untransmitted_bits),
            ("Coding padding bits", counts.coding_padding_bits),
            ("Other observed overhead bits", counts.other_overhead_bits),
        ] {
            if let Some(count) = count {
                rows.push(json!({"label":label,"value":count.to_string()}));
            }
        }
    }
    if let Some(file) = file {
        rows.push(json!({"label":"Original file comparison (errors / bits)",
            "value":format!("{} / {}",file.file.bit_errors,file.file.bits_tested)}));
        rows.push(json!({"label":"Appended fill comparison (errors / bits)",
            "value":format!("{} / {}",file.fill.bit_errors,file.fill.bits_tested)}));
    }
    json!({"recovery":recovery,"word_errors":words,"compared":comparison.bits_tested>0,
        "rows":rows,"metrics":metrics(comparison.bits_tested,comparison.bit_errors,job.summary.payload_ber,
            "Recovered payloads",job.summary.recovered_payloads),
        "recovery_heading":"Payload recovery","error_heading":"Bit errors by payload",
        "error_axis":"Received payload sequence","recovery_scope":"All generated payloads in this profile run.",
        "error_scope":format!("First {MAX_VERIFICATION_WORD_BARS} retained payloads. Omitted details: {omitted}. Without compared bits: {skipped}."),
        "uncompared_retained":skipped,"omitted":omitted})
}

#[cfg(test)]
mod tests {
    use super::bars;

    #[test]
    fn zero_counts_and_mixed_outcomes_keep_honest_coordinates() {
        let zero = bars(vec![("Recovered".into(), 0, false)]);
        assert_eq!(zero["points"][0]["fraction"], 0.0);
        assert_eq!(zero["maximum"], "0");
        let outcomes = bars(vec![
            // Independent 12:3 count ratio: the second bar occupies one quarter.
            ("Recovered".into(), 12, false),
            ("Unrecovered".into(), 3, true),
        ]);
        assert_eq!(outcomes["points"][0]["fraction"], 1.0);
        assert_eq!(outcomes["points"][1]["fraction"], 0.25);
        assert_eq!(outcomes["points"][1]["count"], "3");
        assert_eq!(outcomes["points"][1]["attention"], true);
    }
}
