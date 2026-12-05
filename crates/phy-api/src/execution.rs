/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Exact simulation execution intent and bounded scalar observations.
use crate::{
    retention_support::{fixed_children, RetainedPayload},
    RetainedFootprint,
};
use serde::{Deserialize, Serialize};

/// A termination policy, independent of source and channel configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "WirePolicy")]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum ExecutionPolicy {
    /// Use the original configured allocation.
    #[default]
    Allocation,
    /// Transmit exactly the admitted meaningful source prefix.
    Payload {
        /// Positive source bits before transport or coding padding.
        requested_bits: u64,
    },
}

// Struct variants make unknown allocation fields reject as strictly as payload fields.
/// Decodes allocation-driven execution or an exact, nonzero meaningful payload bit count.
#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
enum WirePolicy {
    Allocation {},
    Payload {
        requested_bits: std::num::NonZeroU64,
    },
}

impl TryFrom<WirePolicy> for ExecutionPolicy {
    /// Allocation-driven default construction always succeeds.
    type Error = std::convert::Infallible;

    fn try_from(policy: WirePolicy) -> Result<Self, Self::Error> {
        Ok(match policy {
            WirePolicy::Allocation {} => Self::Allocation,
            WirePolicy::Payload { requested_bits } => Self::Payload {
                requested_bits: requested_bits.get(),
            },
        })
    }
}

impl ExecutionPolicy {
    /// Identifies the historical allocation-driven policy for compact project storage.
    pub fn is_allocation(&self) -> bool {
        matches!(self, Self::Allocation)
    }

    /// Returns the explicit requested bit count, including zero before validation.
    pub fn requested_bits(self) -> Option<u64> {
        match self {
            Self::Allocation => None,
            Self::Payload { requested_bits } => Some(requested_bits),
        }
    }
}

impl RetainedPayload for ExecutionPolicy {
    fn retained_children(&self) -> Option<RetainedFootprint> {
        fixed_children(self)
    }
}

/// Calculated allocation for one admitted profile or upstream batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionPlan {
    /// Intent evaluated by the planner.
    pub policy: ExecutionPolicy,
    /// Available meaningful information positions in the planned allocation.
    pub capacity_bits: u64,
    /// Planned physical symbols in the stated direction-specific allocation.
    pub symbols: Option<u64>,
    /// Planned upstream frames where applicable.
    pub frames: Option<u64>,
    /// Planned simulator grants where applicable.
    pub grants: Option<u64>,
    /// FEC words for the planned allocation.
    pub codewords: u64,
    /// Estimated physical duration of the stated allocation in nanoseconds.
    pub duration_ns: Option<u64>,
    /// Known unused information bits in the coding input.
    pub coding_padding_bits: Option<u64>,
    /// Known final transport padding outside meaningful source data.
    pub transport_padding_bits: Option<u64>,
}

/// Observed counts for the same run and scope. Absent counters are unavailable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionProgress {
    /// Explicit requested meaningful bits, where configured.
    pub requested_bits: Option<u64>,
    /// Generated meaningful source bits.
    pub generated_bits: Option<u64>,
    /// Meaningful bits carried by actual transmitted units.
    pub transmitted_bits: Option<u64>,
    /// Recovered meaningful bits presented by the receiver.
    pub recovered_bits: Option<u64>,
    /// Meaningful bits independently compared against their source.
    pub compared_bits: Option<u64>,
    /// Errors among the compared bits.
    pub error_bits: Option<u64>,
    /// Requested meaningful bits still awaiting transmission.
    pub untransmitted_bits: Option<u64>,
    /// Observed coding-input padding bits.
    pub coding_padding_bits: Option<u64>,
    /// Other recorded non-payload overhead in bits.
    pub other_overhead_bits: Option<u64>,
    /// Completed physical symbols in this observation.
    pub symbols: Option<u64>,
    /// Completed upstream frames.
    pub frames: Option<u64>,
    /// Completed upstream grants.
    pub grants: Option<u64>,
    /// Completed FEC words in this observation.
    pub codewords: Option<u64>,
}

impl RetainedPayload for ExecutionPlan {
    fn retained_children(&self) -> Option<RetainedFootprint> {
        fixed_children(self)
    }
}

impl RetainedPayload for ExecutionProgress {
    fn retained_children(&self) -> Option<RetainedFootprint> {
        fixed_children(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_wire_preserves_exact_bits_and_validates_shape() {
        let policy = ExecutionPolicy::Payload {
            requested_bits: u64::MAX,
        };
        let encoded = serde_json::to_string(&policy).unwrap();
        assert_eq!(
            serde_json::from_str::<ExecutionPolicy>(&encoded).unwrap(),
            policy
        );
        assert_eq!(ExecutionPolicy::default().requested_bits(), None);
        for invalid in [
            r#"{"mode":"payload","requested_bits":1.5}"#,
            r#"{"mode":"payload","requested_bits":-1}"#,
            r#"{"mode":"allocation","requested_bits":10}"#,
            r#"{"mode":"payload","requested_bits":0}"#,
            r#"{"mode":"payload"}"#,
            r#"{"mode":"continuous"}"#,
        ] {
            assert!(serde_json::from_str::<ExecutionPolicy>(invalid).is_err());
        }
    }
}
