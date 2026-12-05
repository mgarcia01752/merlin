/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Editing one identified upstream input, independently of playback combination.
use super::{
    design::{Record, SINGLE_CAPTURE_COUNT, SINGLE_CAPTURE_POSITION},
    invalid, SyntheticRxmerCapture, SyntheticRxmerRequest, SyntheticRxmerValues,
    MAX_SYNTHETIC_RXMER_REQUEST_BYTES, REQUEST_FORMAT, REQUEST_SCHEMA_VERSION,
};
use crate::{
    common::constants::HERTZ_PER_KILOHERTZ,
    rxmer_export::RangePolicy,
    upstream::{
        bounded_json,
        rxmer_format::{fft_len, MAX_FILE_BYTES},
        ApiResult, RxmerCapture,
    },
    RxmerRecipe,
};
use docsis_ofdm_fec::scenario::FrequencyGrid;
use docsis_ofdma::api::ConfigurationDocument;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// One octet is written as two hexadecimal digits in a persisted SHA-256.
const HEX_DIGITS_PER_BYTE: usize = 2;

/// Identifies the selected measurement baseline by source kind, ID and checksum.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Binding {
    pub(super) kind: SourceKind,
    // Decimal text preserves the native u64 in JavaScript and all JSON transports.
    id: String,
    baseline_sha256: String,
    /// Current CMTS capture bytes bind all header octets and the original null mask.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "docsis_ofdma::configuration::serde_limits::optional_vec::<_, _, MAX_FILE_BYTES>"
    )]
    baseline_pnm: Option<Vec<u8>>,
}

impl Binding {
    fn new(id: u64, hash: String, baseline: Option<&RxmerCapture>) -> Self {
        Self {
            id: id.to_string(),
            baseline_sha256: hash,
            kind: if baseline.is_some() {
                SourceKind::Measured
            } else {
                SourceKind::Synthetic
            },
            baseline_pnm: baseline.map(|capture| capture.original_bytes().to_vec()),
        }
    }

    /// Reads the exact header and source mask from a measured Designer's SHA-bound input.
    /// # Returns
    /// An immutable decoded wire baseline, or None for a precision-native synthetic source.
    /// # Errors
    /// Flags, format, extent, digest or kind inconsistent with the transported original.
    pub(super) fn measured_baseline(&self) -> ApiResult<Option<RxmerCapture>> {
        match (&self.kind, &self.baseline_pnm) {
            (SourceKind::Synthetic, None) => Ok(None),
            (SourceKind::Measured, Some(raw)) => {
                let capture = RxmerCapture::from_pnm(raw)?;
                if capture.original_sha256() != self.baseline_sha256 {
                    return Err(invalid("rxmer.source_designer.baseline_pnm_sha256"));
                }
                Ok(Some(capture))
            }
            _ => Err(invalid("rxmer.source_designer.baseline_pnm_kind")),
        }
    }

    /// Checks the binding's lossless native identity and canonical SHA-256.
    /// # Arguments
    /// * `request` - Editable source request, retaining its admitted header/grid/missing bins.
    /// # Returns
    /// Unit for a nonzero unsigned ID and valid bound source metadata.
    /// # Errors
    /// Ambiguous text, invalid identity or malformed digest.
    pub(super) fn validate(&self, request: &SyntheticRxmerRequest) -> ApiResult<()> {
        let id = self
            .id
            .parse::<u64>()
            .map_err(|_| invalid("rxmer.source_designer.source_id"))?;
        if id == 0
            || self.id != id.to_string()
            || self.baseline_sha256.len() != Sha256::output_size() * HEX_DIGITS_PER_BYTE
            || !self
                .baseline_sha256
                .bytes()
                .all(|value| value.is_ascii_hexdigit() && !value.is_ascii_uppercase())
        {
            return Err(invalid("rxmer.source_designer.binding"));
        }
        if let Some(capture) = self.measured_baseline()? {
            check_bound_request(capture_request(&capture)?, request)?;
        }
        Ok(())
    }
}

/// Distinguishes measured and synthetic baselines for an upstream RxMER design.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum SourceKind {
    Measured,
    Synthetic,
}

/// Converts source metadata and current wire readings into an editable explicit baseline.
/// # Arguments
/// * `capture` - Associated original or derivative whose header remains authoritative.
/// # Returns
/// An explicit existing-wire-grid request.
/// # Errors
/// Unsupported averaging or flag metadata for an associated measured plan. The raw
/// CCAP identity remains authoritative, including when no UTF-8 rendering exists.
pub(in crate::upstream) fn capture_request(
    capture: &RxmerCapture,
) -> ApiResult<SyntheticRxmerRequest> {
    let h = capture.header();
    // A missing UTF-8 rendering stays blank. The bound file carries every identity octet.
    let ccap = capture.ccap_id_text().unwrap_or_default();
    Ok(SyntheticRxmerRequest {
        format: REQUEST_FORMAT.into(),
        schema_version: REQUEST_SCHEMA_VERSION,
        capture_time_epoch_seconds: h.capture_time_epoch_seconds,
        if_index: h.if_index,
        ccap_id: ccap.into(),
        rpd_id: h.rpd_id,
        rpd_port: h.rpd_port,
        cm_mac: h.cm_mac,
        number_of_averages: u8::try_from(h.number_of_averages)
            .map_err(|_| invalid("rxmer.source_designer.averages"))?,
        pre_eq_enabled: capture
            .pre_eq_enabled()
            .ok_or_else(|| invalid("rxmer.source_designer.pre_eq"))?,
        subcarrier_zero_hz: h.subcarrier_zero_hz,
        first_active_subcarrier: h.first_active_subcarrier,
        subcarrier_spacing_khz: h.subcarrier_spacing_khz,
        range_policy: RangePolicy::Reject,
        values: SyntheticRxmerValues::Samples {
            readings_db: capture.readings_db().to_vec(),
        },
    })
}

/// Serializes a bounded individual-source draft without changing the source.
/// # Arguments
/// * `request` - Exact current baseline and immutable source metadata.
/// * `id`, `hash`, `baseline` - Native source identity, baseline digest and precision domain.
/// # Returns
/// The existing Designer envelope with an additional immutable source witness.
/// # Errors
/// Serialization or bounded transport overflow.
pub(in crate::upstream) fn source_design(
    request: SyntheticRxmerRequest,
    id: u64,
    hash: String,
    baseline: Option<&RxmerCapture>,
) -> ApiResult<String> {
    let source = Binding::new(id, hash, baseline);
    bounded_json(
        &Record::bound(request, source),
        MAX_SYNTHETIC_RXMER_REQUEST_BYTES,
    )
}

/// Validates a bound Designer draft against its current individual native source.
/// # Arguments
/// * `expected`, `id`, `hash`, `baseline` - Accepted request and source witness.
/// * `design` - Received edited JSON from the public Designer.
/// # Returns
/// Native recipe results and the selected wire-range policy.
/// # Errors
/// A stale/foreign source, changed header/grid/missing bins or invalid recipe.
pub(in crate::upstream) fn edited_values(
    expected: SyntheticRxmerRequest,
    id: u64,
    hash: String,
    baseline: Option<&RxmerCapture>,
    design: &str,
) -> ApiResult<(Vec<Option<f64>>, RangePolicy)> {
    let record = Record::parse(design)?;
    if record.source != Some(Binding::new(id, hash, baseline)) {
        return Err(invalid("rxmer.source_designer.stale_or_foreign_source"));
    }
    let values = check_bound_request(expected, &record.request)?;
    let result = native_values(&record, values)?;
    Ok((result, record.request.range_policy))
}

fn check_bound_request(
    mut expected: SyntheticRxmerRequest,
    request: &SyntheticRxmerRequest,
) -> ApiResult<&[Option<f64>]> {
    let source = std::mem::replace(&mut expected.values, request.values.clone());
    expected.range_policy = request.range_policy;
    if *request != expected {
        return Err(invalid("rxmer.source_designer.source_metadata_or_grid"));
    }
    let (
        SyntheticRxmerValues::Samples {
            readings_db: original,
        },
        SyntheticRxmerValues::Samples {
            readings_db: values,
        },
    ) = (source, &request.values)
    else {
        return Err(invalid("rxmer.source_designer.explicit_values"));
    };
    if values.len() != original.len()
        || values
            .iter()
            .zip(&original)
            .any(|(a, b)| a.is_some() != b.is_some())
    {
        return Err(invalid("rxmer.source_designer.source_extent_or_missing"));
    }
    Ok(values)
}

/// Applies effects to the precise declared physical source grid.
/// # Arguments
/// * `record`, `values` - Validated Designer envelope and explicit baseline values.
/// # Returns
/// Native dB/null readings before any optional wire conversion.
/// # Errors
/// Invalid FFT, extent, nonfinite readings, or unrepresentable recipe results.
pub(super) fn native_values(
    record: &Record,
    values: &[Option<f64>],
) -> ApiResult<Vec<Option<f64>>> {
    let fft = match record.source.as_ref().map(|source| source.kind) {
        Some(SourceKind::Measured) => fft_len(record.request.subcarrier_spacing_khz)
            .ok_or_else(|| invalid("rxmer.source_designer.invalid_grid_or_readings"))?,
        _ => record.request.validated_fft()?,
    };
    let first = usize::from(record.request.first_active_subcarrier);
    if values.is_empty()
        || first >= fft
        || values.len() > fft - first
        || values.iter().flatten().any(|value| !value.is_finite())
    {
        return Err(invalid("rxmer.source_designer.invalid_grid_or_readings"));
    }
    if record.recipe == RxmerRecipe::default() {
        return Ok(values.to_vec());
    }
    let grid = FrequencyGrid {
        zero_frequency_hz: record.request.subcarrier_zero_hz,
        first_subcarrier_index: record.request.first_active_subcarrier,
        spacing_hz: u32::from(record.request.subcarrier_spacing_khz) * HERTZ_PER_KILOHERTZ,
        sample_count: values.len(),
    };
    record
        .recipe
        .apply(&grid, values, SINGLE_CAPTURE_POSITION, SINGLE_CAPTURE_COUNT)
        .map_err(|_| invalid("rxmer.source_designer.recipe"))
}

pub(super) fn synthetic_source(
    document: &ConfigurationDocument,
    source_id: u64,
) -> ApiResult<(SyntheticRxmerRequest, String)> {
    let preset = document
        .presets
        .iter()
        .find(|p| p.id == document.selected_preset)
        .ok_or_else(|| invalid("rxmer.source_designer.preset"))?;
    let source = document
        .simulation
        .synthetic_rxmer
        .as_ref()
        .and_then(|p| p.sources.iter().find(|s| s.id == source_id))
        .ok_or_else(|| invalid("rxmer.source_designer.source_id"))?;
    // The model carries no capture metadata. These fixed export fields designate
    // an explicitly synthetic artifact and never replace an observed header.
    let request = SyntheticRxmerRequest {
        format: REQUEST_FORMAT.into(),
        schema_version: REQUEST_SCHEMA_VERSION,
        capture_time_epoch_seconds: 0,
        if_index: 0,
        ccap_id: "synthetic-cmts.merlin.invalid".into(),
        rpd_id: [0; crate::upstream::rxmer_format::RPD_ID_BYTES],
        rpd_port: 0,
        cm_mac: preset.assignment.cm_mac,
        number_of_averages: 1,
        pre_eq_enabled: false,
        subcarrier_zero_hz: preset.channel.subcarrier_zero_hz,
        first_active_subcarrier: 0,
        subcarrier_spacing_khz: preset.channel.subcarrier_spacing_khz,
        values: SyntheticRxmerValues::Samples {
            readings_db: source.mer_db.clone(),
        },
        range_policy: RangePolicy::Reject,
    };
    let hash = format!("{:x}", Sha256::digest(serde_json::to_vec(&request)?));
    Ok((request, hash))
}

impl SyntheticRxmerCapture {
    /// Previews individual-source edits at the precision used by that source's controller.
    /// # Arguments
    /// * `design` - Bounded, source-bound Designer envelope and explicit baseline.
    /// # Returns
    /// Effective dB/null values. Synthetic references retain native precision. Measured
    /// derivatives apply the requested CMTS wire-range policy and quarter-dB encoding.
    /// # Errors
    /// Invalid metadata, grid, recipe, source type or unrepresentable measured output.
    pub fn source_design_readings(design: &str) -> ApiResult<Vec<Option<f64>>> {
        let record = Record::parse(design)?;
        let source = record
            .source
            .as_ref()
            .ok_or_else(|| invalid("rxmer.source_designer.missing_binding"))?;
        let SyntheticRxmerValues::Samples { readings_db } = &record.request.values else {
            return Err(invalid("rxmer.source_designer.explicit_values"));
        };
        let values = native_values(&record, readings_db)?;
        if source.kind == SourceKind::Synthetic {
            return Ok(values);
        }
        values
            .into_iter()
            .map(|reading| {
                reading
                    .map(|value| {
                        crate::common::rxmer::quantize(value, record.request.range_policy)
                            .map(|q| q.decoded_db)
                            .map_err(|_| invalid("measured.derived_rxmer_wire_range"))
                    })
                    .transpose()
            })
            .collect()
    }

    /// Opens one native synthetic source's current exact dB/null FFT grid for editing.
    /// # Arguments
    /// * `document` - Accepted configuration containing an explicit synthetic source.
    /// * `source_id` - Original source ID independent of its position in playback.
    /// # Returns
    /// A bounded source-bound Designer envelope with synthetic export metadata and no effects.
    /// # Errors
    /// Rejects unknown source/preset or nonrepresentable bounded output.
    pub fn configuration_source_design(
        document: &ConfigurationDocument,
        source_id: u64,
    ) -> ApiResult<String> {
        document.validate()?;
        let (request, hash) = synthetic_source(document, source_id)?;
        source_design(request, source_id, hash, None)
    }

    /// Applies a design to one source and retains its native numerical precision.
    /// # Arguments
    /// * `document` - Current accepted configuration, left unchanged on every outcome.
    /// * `source_id` - Original ID of the individual input.
    /// * `design` - Source-bound design with the original grid and missing positions.
    /// # Returns
    /// Validated configuration retaining all other sources, time offsets, playback and provenance.
    /// # Errors
    /// Rejects stale/foreign input, metadata or grid changes and unsupported scientific values.
    pub fn apply_to_configuration_source(
        document: &ConfigurationDocument,
        source_id: u64,
        design: &str,
    ) -> ApiResult<ConfigurationDocument> {
        document.validate()?;
        let (request, hash) = synthetic_source(document, source_id)?;
        let (readings, _) = edited_values(request, source_id, hash, None, design)?;
        let mut candidate = document.clone();
        let target = candidate
            .simulation
            .synthetic_rxmer
            .as_mut()
            .and_then(|p| p.sources.iter_mut().find(|s| s.id == source_id))
            .ok_or_else(|| invalid("rxmer.source_designer.source_id"))?;
        target.mer_db = readings;
        candidate.validate()?;
        Ok(candidate)
    }
}
