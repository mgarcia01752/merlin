/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Display coordinates and exact counter text for independent source comparisons.
use super::constants::BER_MANTISSA_DECIMAL_PLACES;
use serde_json::{json, Value};

/// Formats a native BER without altering its denominator, absence or exact zero.
/// # Arguments
/// * `ber` - Optional ratio from the direction's independent source verifier.
/// # Returns
/// Unavailable, zero or the existing scientific-notation precision.
pub(crate) fn ber_label(ber: Option<f64>) -> String {
    match ber {
        None => "Unavailable".into(),
        Some(0.0) => "0".into(),
        Some(value) => format!(
            "{value:.precision$e}",
            precision = BER_MANTISSA_DECIMAL_PLACES
        ),
    }
}

/// Converts native counts to independent display strings and normalized bar lengths.
/// # Arguments
/// * `entries` - Bounded ordered labels, counters and original attention flags.
/// # Returns
/// Exact decimal counts and a display fraction relative to the chart maximum.
pub(crate) fn bars(entries: Vec<(String, u64, bool)>) -> Value {
    let maximum = entries.iter().map(|entry| entry.1).max().unwrap_or(0);
    let scale = maximum.max(1) as f64;
    let description = entries
        .iter()
        .map(|(label, count, _)| format!("{label}: {count}"))
        .collect::<Vec<_>>()
        .join(", ");
    let points: Vec<_> = entries.into_iter().map(|(label, count, attention)| {
        json!({"label":label,"count":count.to_string(),"fraction":count as f64/scale,"attention":attention})
    }).collect();
    json!({"points":points,"maximum":maximum.to_string(),"description":description})
}

/// Projects each native count as text before transferring it across JavaScript.
/// # Arguments
/// * `compared`, `errors`, `ber` - Actual whole-report comparison fields.
/// * `coverage_label`, `coverage` - Direction-specific fourth metric with its own unit.
/// # Returns
/// Four labeled cards with stable accessibility identities.
pub(crate) fn metrics(
    compared: u64,
    errors: u64,
    ber: Option<f64>,
    coverage_label: &str,
    coverage: u64,
) -> Value {
    let available_ber = if compared == 0 { None } else { ber };
    json!([
        {"key":"prbsComparedBits","label":"Compared bits","value":compared.to_string()},
        {"key":"prbsBitErrors","label":"Bit errors","value":errors.to_string(),"alert":errors>0},
        {"key":"prbsBer","label":"Bit error ratio","value":ber_label(available_ber),"alert":errors>0},
        {"key":"prbsCoverage","label":coverage_label,"value":coverage.to_string()}
    ])
}

#[cfg(test)]
mod tests {
    use super::{bars, metrics};
    use serde_json::json;

    #[test]
    fn independent_counters_preserve_full_width_and_absent_denominators() {
        // First integer above the exact consecutive range of a JavaScript Number.
        const WIDE_COUNT: u64 = (1 << 53) + 1;
        assert_eq!(
            metrics(WIDE_COUNT, 0, Some(0.0), "Grants", 1)[0]["value"],
            "9007199254740993"
        );
        assert_eq!(
            metrics(WIDE_COUNT, 0, Some(0.0), "Grants", 1)[2]["value"],
            "0"
        );
        assert_eq!(metrics(0, 0, None, "Grants", 0)[2]["value"], "Unavailable");
        assert_eq!(
            metrics(0, 0, Some(0.0), "Grants", 0)[2]["value"],
            "Unavailable"
        );
        let empty = bars(vec![]);
        assert_eq!(empty["points"], json!([]));
        assert_eq!(empty["description"], "");
    }
}
