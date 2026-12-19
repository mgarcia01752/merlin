/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Native bounded upstream measurement admission, separate from PHY processing.
mod association;
pub(crate) use association::capture_epoch;
mod constants;
mod pre_eq;
mod pre_eq_response;
mod rxmer;
mod rxmer_format;
mod source_json;
mod synthetic_rxmer;
mod ucd;
mod ucd_projection;
pub use association::{
    CaptureAssociation, CaptureEvent, CaptureProbe, CaptureSource, MeasuredExperiment,
};
use docsis_ofdma::api::Iq;
pub use docsis_ofdma::api::{ApiError, ApiResult, CaptureFailure};
pub use pre_eq::{PreEqCapture, PreEqCaptureKind, PreEqHeader};
pub use pre_eq_response::{
    analyze_pre_eq, CorrectionActivation, CorrectionOperation, CorrectionPlane, PreEqMetric,
    PreEqOrigin, PreEqResponse,
};
pub use rxmer::{RxmerCapture, RxmerHeader};
pub use synthetic_rxmer::{
    ConfiguredRxmerExport, SyntheticRxmerCapture, SyntheticRxmerRequest, SyntheticRxmerValues,
    MAX_SYNTHETIC_RXMER_REQUEST_BYTES,
};
pub use ucd::{UcdBurst, UcdCapture, UcdHeader, UcdTlv};
pub use ucd_projection::reassemble_ucd;

pub(crate) fn bounded_json(value: &impl serde::Serialize, maximum: usize) -> ApiResult<String> {
    Ok(pnm::common::json::to_json(value, maximum)?)
}

fn decoder_error(error: pnm::diagnostic::ParseError) -> ApiError {
    use pnm::diagnostic::ErrorCode;
    let category = match error.code {
        ErrorCode::LimitExceeded | ErrorCode::ArithmeticOverflow => CaptureFailure::ResourceLimit,
        ErrorCode::UnsupportedType
        | ErrorCode::UnsupportedVersion
        | ErrorCode::UnsupportedLayout
        | ErrorCode::UnsupportedDecoder => CaptureFailure::Unsupported,
        ErrorCode::InvalidField | ErrorCode::Truncated | ErrorCode::LengthMismatch => {
            CaptureFailure::InvalidInput
        }
    };
    ApiError::Capture {
        category,
        field: error.field,
        offset: error.offset,
    }
}
