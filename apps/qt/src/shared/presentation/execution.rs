/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Exact textual entry and scalar presentation at the shared workbench boundary.
use super::constants::{MINUTES_PER_HOUR, SECONDS_PER_HOUR, SECONDS_PER_MINUTE};
use merlin::common::{ExecutionPlan, ExecutionPolicy, PayloadAmount, PayloadUnit};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Formats the active run's native millisecond counter for the desktop clock.
/// # Arguments
/// * `milliseconds` - Elapsed time supplied by the owning direction.
/// # Returns
/// Hours, minutes and seconds, with hours allowed to exceed two digits.
pub(crate) fn elapsed_clock(milliseconds: u64) -> String {
    let seconds = std::time::Duration::from_millis(milliseconds).as_secs();
    // Clock fields use at least two display digits; hours remain unbounded.
    format!(
        "{:02}:{:02}:{:02}",
        seconds / SECONDS_PER_HOUR,
        seconds / SECONDS_PER_MINUTE % MINUTES_PER_HOUR,
        seconds % SECONDS_PER_MINUTE
    )
}

/// Upper bound for one small mode, decimal amount and unit selector.
pub(crate) const MAX_ENTRY_BYTES: usize = 256;

/// Describes an allocation-driven run or an exact amount entered with a payload unit.
#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
enum Entry {
    Allocation {},
    Payload { value: String, unit: PayloadUnit },
}

/// Reads either a validated canonical policy or one exact desktop amount.
/// # Arguments
/// * `text` - Bounded JSON. Interactive magnitudes are decimal digit strings.
/// # Returns
/// A positive exact policy, or the field error before any accepted state changes.
pub(crate) fn parse_entry(text: &str) -> Result<ExecutionPolicy, String> {
    if text.len() > MAX_ENTRY_BYTES {
        return Err("Execution control request exceeds the input limit.".into());
    }
    if let Ok(Entry::Allocation {}) = serde_json::from_str::<Entry>(text) {
        return Ok(ExecutionPolicy::Allocation);
    }
    if let Ok(Entry::Payload { value, unit }) = serde_json::from_str::<Entry>(text) {
        if !value.bytes().all(|digit| digit.is_ascii_digit()) {
            return Err("Enter a whole number of bits, bytes, KiB or MiB.".into());
        }
        let value = value
            .parse()
            .map_err(|_| "Enter a positive whole number within the bit-count limit.")?;
        let requested_bits = PayloadAmount { value, unit }
            .checked_bits()
            .ok_or("Payload must contain at least one bit and fit the bit-count limit.")?;
        return Ok(ExecutionPolicy::Payload { requested_bits });
    }
    match serde_json::from_str(text) {
        Ok(
            policy @ ExecutionPolicy::Payload {
                requested_bits: 1..,
            },
        ) => Ok(policy),
        _ => Err("Invalid execution mode or payload length.".into()),
    }
}

/// Encodes finite native presentation fields with lossless decimal integer text.
/// # Arguments
/// * `value` - A bounded native execution policy, plan or progress record.
/// # Returns
/// A JSON projection that preserves nulls, state tags and full-width counters.
pub(crate) fn display(value: impl Serialize) -> Value {
    fn stringify(value: &mut Value) {
        match value {
            Value::Number(number) if number.is_u64() || number.is_i64() => {
                *value = Value::String(number.to_string());
            }
            Value::Array(values) => values.iter_mut().for_each(stringify),
            Value::Object(values) => values.values_mut().for_each(stringify),
            _ => {}
        }
    }
    let mut encoded = serde_json::to_value(value).expect("Execution metadata is serializable");
    stringify(&mut encoded);
    encoded
}

/// Adds physical display units to an already admitted native plan.
///
/// # Arguments
/// * `plan` - The direction's scalar allocation, with its modeled duration.
/// # Returns
/// Lossless whole/fractional bytes and approximate meaningful bits per second.
pub(crate) fn plan_display(plan: &ExecutionPlan) -> Value {
    let mut value = display(plan);
    if let Some(bits) = plan.policy.requested_bits() {
        let bits_per_byte = u64::from(u8::BITS);
        let bytes = bits / bits_per_byte;
        let tail = bits % bits_per_byte;
        value["requested_bytes"] = if tail == 0 {
            bytes.to_string()
        } else {
            format!("{bytes} + {tail}/{bits_per_byte}")
        }
        .into();
        if let Some(duration_ns) = plan.duration_ns.filter(|duration| *duration != 0) {
            let seconds = std::time::Duration::from_nanos(duration_ns).as_secs_f64();
            value["throughput_bps"] = format!("{:.2}", bits as f64 / seconds).into();
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entry_units_and_wide_decimal_text_are_exact() {
        for (entry, expected) in [
            (r#"{"mode":"payload","value":"1500","unit":"bytes"}"#, 12000),
            (r#"{"mode":"payload","value":"1","unit":"mib"}"#, 8388608),
            (
                r#"{"mode":"payload","requested_bits":18446744073709551615}"#,
                u64::MAX,
            ),
        ] {
            let policy = parse_entry(entry).unwrap();
            assert_eq!(policy.requested_bits(), Some(expected));
            assert_eq!(display(policy)["requested_bits"], expected.to_string());
        }
        for invalid in ["0", "-1", "+1", "1.1", "", "18446744073709551616"] {
            let entry = serde_json::json!({"mode":"payload","unit":"bits","value":invalid});
            assert!(parse_entry(&entry.to_string()).is_err());
        }
        assert!(parse_entry(r#"{"mode":"allocation","value":"10"}"#).is_err());
    }
}
