/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Safe lossless reconstruction API. Analysis JSON and all scientific owners stay unchanged.
pub mod model;
mod projection;
mod writer;
use crate::pnm::parser::pnm_header::PnmFormatVersion;
use crate::{
    diagnostic::{ErrorCode, ParseError},
    pnm::parser::{parse_limits::ParseLimits, pnm_file::PnmFile},
};
use model::{CodecHeader, CodecJson, EncodedCapture, MeasurementFields};
use serde::{Deserialize, Serialize};

const SCHEMA_VERSION: u16 = 1;
const MAX_CODEC_SAMPLE_BUDGET: usize = 1_048_576;
/// Application safety ceilings, not protocol maxima; lower caller budgets are supported.
#[derive(Debug, Clone, Copy)]
pub struct CodecLimits {
    pub max_binary_bytes: usize,
    pub max_text_bytes: usize,
    pub max_samples: usize,
}
impl Default for CodecLimits {
    /// Supplies the existing binding's input/text and native sample defaults.
    /// # Returns
    /// 64 MiB binary, 32 MiB text and core's default sample budget.
    fn default() -> Self {
        Self {
            max_binary_bytes: 64 * 1024 * 1024,
            max_text_bytes: 32 * 1024 * 1024,
            max_samples: ParseLimits::default().max_samples,
        }
    }
}
impl CodecLimits {
    fn validate(self) -> Result<Self, ParseError> {
        let ceiling = Self::default();
        if self.max_binary_bytes > ceiling.max_binary_bytes
            || self.max_text_bytes == 0
            || self.max_text_bytes > ceiling.max_text_bytes
            || self.max_samples > MAX_CODEC_SAMPLE_BUDGET
        {
            return Err(error(ErrorCode::LimitExceeded, "codec_limits"));
        }
        Ok(self)
    }
}
/// Owned versioned wire model, with explicit protocol fields rather than original-file passthrough.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodecDocument {
    pub schema_version: u16,
    pub header: CodecHeader,
    pub measurement: MeasurementFields,
}
impl CodecDocument {
    /// Decodes complete binary through the existing native dispatch, then copies raw reconstruction fields.
    /// # Arguments
    /// * `bytes` - Complete input, never overwritten or retained by reference.
    /// * `limits` - Binary/text/sample resource policy within binding safety ceilings.
    /// # Returns
    /// Owned exact wire fields; no reference to the supplied input remains.
    /// # Errors
    /// Preserves core unsupported/length/field diagnostics and rejects oversized input.
    pub fn from_bytes(bytes: &[u8], limits: CodecLimits) -> Result<Self, ParseError> {
        let limits = limits.validate()?;
        if bytes.len() > limits.max_binary_bytes {
            return Err(error(ErrorCode::LimitExceeded, "input_bytes"));
        }
        let file = PnmFile::from_bytes(bytes);
        let capture = file.decode(ParseLimits {
            max_samples: limits.max_samples,
        })?;
        let header = file.header().map_err(Clone::clone)?;
        let header_model = header.to_model().pnm_header;
        Ok(Self {
            schema_version: SCHEMA_VERSION,
            header: CodecHeader {
                signature: header.descriptor().signature,
                format_version: PnmFormatVersion {
                    major: header_model.major_version,
                    minor: header_model.minor_version,
                },
                capture_time: header_model.capture_time,
            },
            measurement: projection::fields(&capture),
        })
    }
    /// Reconstructs a strict versioned lossless document and validates its binary interpretation.
    /// # Arguments
    /// * `text` - Codec JSON, distinct from existing analysis JSON. Unknown fields are rejected.
    /// * `limits` - Bounds input text, binary output and native sample work.
    /// # Returns
    /// Validated owned reconstruction fields, with all raw integers unchanged.
    /// # Errors
    /// InvalidField/codec_json for malformed/type-invalid JSON; native diagnostics for invalid fields,
    /// UnsupportedVersion for codec schema/version and LimitExceeded for policy/output budgets.
    pub fn from_json(text: &str, limits: CodecLimits) -> Result<Self, ParseError> {
        let limits = limits.validate()?;
        if text.len() > limits.max_text_bytes {
            return Err(error(ErrorCode::LimitExceeded, "codec_json"));
        }
        let document: Self =
            serde_json::from_str(text).map_err(|_| error(ErrorCode::InvalidField, "codec_json"))?;
        document.to_bytes(limits)?;
        Ok(document)
    }
    /// Rebuilds a complete binary by writing typed fields in their verified wire order.
    /// # Arguments
    /// * `limits` - Maximum emitted bytes and native sample-validation budget.
    /// # Returns
    /// A newly allocated capture; no saved original binary is used as encoding output.
    /// # Errors
    /// Rejects invalid schema/header/body, unrepresentable counts, unsupported types, output limits
    /// and existing decoder errors. No truncation, default fields or numeric re-quantization occurs.
    pub fn to_bytes(&self, limits: CodecLimits) -> Result<EncodedCapture, ParseError> {
        let limits = limits.validate()?;
        if self.schema_version != SCHEMA_VERSION {
            return Err(error(ErrorCode::UnsupportedVersion, "codec_schema"));
        }
        let bytes = writer::encode(self, limits.max_binary_bytes)?;
        PnmFile::from_bytes(&bytes).decode(ParseLimits {
            max_samples: limits.max_samples,
        })?;
        Ok(bytes)
    }
    /// Serializes validated exact reconstruction fields; analysis JSON is intentionally unchanged.
    /// # Arguments
    /// * `limits` - Maximum binary/sample work for validation and maximum text output bytes.
    /// # Returns
    /// Stable pretty codec JSON with integer raw values, padding, counters and explicit identity.
    /// # Errors
    /// Native validation errors or LimitExceeded/codec_json when bounded serialization fails.
    pub fn to_json(&self, limits: CodecLimits) -> Result<CodecJson, ParseError> {
        self.to_bytes(limits)?;
        crate::common::json::to_json(self, limits.max_text_bytes)
            .map_err(|_| error(ErrorCode::LimitExceeded, "codec_json"))
    }
}
fn error(code: ErrorCode, field: &'static str) -> ParseError {
    ParseError {
        code,
        offset: 0,
        field,
    }
}
