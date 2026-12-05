/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Basic admission diagnostics carry original source coordinates across adapters.
use crate::api::{ApiError, ErrorCode};
use serde::Serialize;
use std::fmt;

/// Structured validation failure for a Basic document or passive inspection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BasicOfdmaError {
    /// Shared nominal error category.
    pub category: ErrorCode,
    /// Stable Basic contract field identifier.
    pub field: &'static str,
    /// RFC 6901 location in the exact original recipe (empty for its root).
    pub pointer: String,
    /// Source half-open carrier-center interval in Hz when available.
    pub interval: Option<[u32; 2]>,
    /// Affected advertised, requested, or selected profile when available.
    pub iuc: Option<crate::types::IntervalUsageCode>,
    /// Original parser or scientific domain diagnostic when applicable.
    pub cause: Option<String>,
}

impl BasicOfdmaError {
    pub(super) fn new(
        category: ErrorCode,
        field: &'static str,
        pointer: impl Into<String>,
    ) -> Self {
        Self {
            category,
            field,
            pointer: pointer.into(),
            interval: None,
            iuc: None,
            cause: None,
        }
    }

    pub(super) fn invalid(field: &'static str, pointer: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidInput, field, pointer)
    }

    pub(super) fn native(pointer: &str, error: impl Into<ApiError>) -> Self {
        let error = error.into();
        let mut diagnostic = Self::new(error.category(), "configuration.native", pointer);
        diagnostic.cause = Some(error.to_string());
        diagnostic
    }

    pub(super) fn interval(mut self, interval: [u32; 2]) -> Self {
        self.interval = Some(interval);
        self
    }

    pub(super) fn iuc(mut self, iuc: crate::types::IntervalUsageCode) -> Self {
        self.iuc = Some(iuc);
        self
    }
}

impl fmt::Display for BasicOfdmaError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:?}: {} at {}",
            self.category, self.field, self.pointer
        )?;
        if let Some(cause) = &self.cause {
            write!(formatter, " ({cause})")?;
        }
        Ok(())
    }
}
impl std::error::Error for BasicOfdmaError {}

impl BasicOfdmaError {
    pub(super) fn native_for_run(error: ApiError, iuc: crate::types::IntervalUsageCode) -> Self {
        use crate::PhyError;
        let field = match &error {
            ApiError::Domain(
                PhyError::InvalidInput { field }
                | PhyError::ResourceLimit { field }
                | PhyError::Unsupported { field }
                | PhyError::Association { field },
            ) => *field,
            _ => "configuration.native",
        };
        let pointer = match field {
            "waveform.frame_symbols" => "/channel/symbols_per_frame",
            "waveform" => "/channel",
            "configuration.maximum_pilot_gap" => "/receiver/maximum_pilot_gap",
            "receiver.policy" => "/receiver/ldpc_max_iterations",
            "configuration.run_counts" => "/simulation/frames",
            "experiment.options" => "/simulation/grants",
            value if value.starts_with("pre_eq") || value.starts_with("preeq") => {
                "/pre_equalization/parameters"
            }
            value if value.starts_with("ucd.") => "/channel",
            _ => "/simulation",
        };
        let mut diagnostic = Self::native(pointer, error).iuc(iuc);
        diagnostic.field = field;
        diagnostic
    }
}
