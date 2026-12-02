/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Direction-neutral quantity of meaningful source data in a fixed-length run.
use crate::{
    retention_support::{fixed_children, RetainedPayload},
    RetainedFootprint,
};
use serde::{Deserialize, Serialize};

/// Unit chosen by the caller for a payload request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PayloadUnit {
    /// Individual meaningful source bits, including a possible partial byte.
    Bits,
    /// Whole eight-bit bytes before coding or transport padding.
    Bytes,
}

/// Requested source length with the original display unit retained for Save/Open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadAmount {
    /// Positive count in the explicitly selected unit.
    pub value: u64,
    /// Unit of the count.
    pub unit: PayloadUnit,
}

impl PayloadAmount {
    /// Converts the requested amount to a positive count of source bits.
    ///
    /// # Returns
    /// Exact bit count, or `None` for zero or overflow. Each PHY applies its
    /// own execution and resource limits after this lossless conversion.
    pub fn checked_bits(self) -> Option<u64> {
        if self.value == 0 {
            return None;
        }
        match self.unit {
            PayloadUnit::Bits => Some(self.value),
            PayloadUnit::Bytes => self.value.checked_mul(u64::from(u8::BITS)),
        }
    }
}

impl RetainedPayload for PayloadAmount {
    fn retained_children(&self) -> Option<RetainedFootprint> {
        fixed_children(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_units_preserve_bit_precision_and_reject_overflow() {
        for (value, unit, bits) in [
            (13, PayloadUnit::Bits, Some(13)),
            (13, PayloadUnit::Bytes, Some(104)),
            (0, PayloadUnit::Bits, None),
            (u64::MAX, PayloadUnit::Bytes, None),
        ] {
            let request = PayloadAmount { value, unit };
            assert_eq!(request.checked_bits(), bits);
            let json = serde_json::to_string(&request).unwrap();
            assert_eq!(
                serde_json::from_str::<PayloadAmount>(&json).unwrap(),
                request
            );
        }
    }
}
