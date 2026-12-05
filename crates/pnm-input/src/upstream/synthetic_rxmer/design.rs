/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Upstream file design reusing the unchanged generic Rust RxMER effect kernel.
use super::{
    invalid, limit, ApiResult, SyntheticRxmerCapture, SyntheticRxmerRequest, SyntheticRxmerValues,
    MAX_SYNTHETIC_RXMER_REQUEST_BYTES,
};
use crate::{common::constants::HERTZ_PER_KILOHERTZ, RxmerRecipe};
use docsis_ofdm_fec::scenario::FrequencyGrid;
use docsis_ofdma::api::{ConfigurationDocument, RxmerDocument, RxmerSelectionDocument};
use serde::{Deserialize, Serialize};

// One file represents one synthetic source, independently of any prior selection.
const DESIGNED_SOURCE_ID: u64 = 1;
const DESIGN_SCHEMA_VERSION: u32 = 1;
const DESIGN_FORMAT: &str = "merlin.upstream.rxmer-design";
pub(super) const SINGLE_CAPTURE_POSITION: usize = 1;
pub(super) const SINGLE_CAPTURE_COUNT: usize = 1;

/// Persists the synthetic RxMER request, edit recipe and optional baseline identity.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    format: String,
    schema_version: merlin_api::types::SchemaVersion,
    pub(super) request: SyntheticRxmerRequest,
    pub(super) recipe: RxmerRecipe,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) source: Option<super::source::Binding>,
}

impl SyntheticRxmerCapture {
    /// Designs one synthetic CMTS file from an immutable explicit baseline.
    ///
    /// # Arguments
    /// * `request` - Existing metadata, physical grid, values and wire range policy.
    /// * `recipe` - Shared frequency effects on this single capture; no PLC roles.
    ///
    /// # Returns
    /// Original binary/capture access plus baseline/recipe provenance. Effects
    /// apply to requested dB values before the existing quarter-dB conversion.
    ///
    /// # Errors
    /// Rejects invalid metadata, overflowing grid, invalid effects/scopes, missing
    /// bounds and wire values outside the selected conversion policy. No I/O,
    /// association, simulation or caller mutation occurs.
    pub fn design(request: &SyntheticRxmerRequest, recipe: &RxmerRecipe) -> ApiResult<Self> {
        let baseline_capture = Self::generate(request)?;
        let baseline: Vec<_> = match &request.values {
            SyntheticRxmerValues::Flat { mer_db, .. } => baseline_capture
                .capture
                .readings_db()
                .iter()
                .map(|reading| reading.map(|_| *mer_db))
                .collect(),
            SyntheticRxmerValues::Samples { readings_db } => readings_db.clone(),
        };
        let grid = FrequencyGrid {
            zero_frequency_hz: request.subcarrier_zero_hz,
            first_subcarrier_index: request.first_active_subcarrier,
            spacing_hz: u32::from(request.subcarrier_spacing_khz) * HERTZ_PER_KILOHERTZ,
            sample_count: baseline.len(),
        };
        let readings_db = recipe
            .apply(
                &grid,
                &baseline,
                SINGLE_CAPTURE_POSITION,
                SINGLE_CAPTURE_COUNT,
            )
            .map_err(|_| invalid("synthetic_rxmer.recipe"))?;
        let mut materialized = request.clone();
        materialized.values = SyntheticRxmerValues::Samples { readings_db };
        let mut generated = Self::generate(&materialized)?;
        generated.design = Some(Box::new(Record {
            format: DESIGN_FORMAT.into(),
            schema_version: DESIGN_SCHEMA_VERSION,
            request: request.clone(),
            recipe: recipe.clone(),
            source: None,
        }));
        Ok(generated)
    }

    /// Parses a bounded, versioned upstream design and invokes the typed operation.
    ///
    /// # Arguments
    /// * `input` - Format `merlin.upstream.rxmer-design`, version 1, request/recipe.
    ///
    /// # Returns
    /// An owned synthetic artifact retaining both original design and wire values.
    ///
    /// # Errors
    /// Rejects excessive bytes, malformed/unknown fields, unsupported versions and
    /// the same scientific domains as `design`; previously accepted inputs survive.
    pub fn design_from_json(input: &str) -> ApiResult<Self> {
        let record = Record::parse(input)?;
        let baseline = record
            .source
            .as_ref()
            .map(|source| source.measured_baseline())
            .transpose()?
            .flatten();
        let mut designed = if let Some(capture) = baseline {
            let SyntheticRxmerValues::Samples { readings_db } = &record.request.values else {
                return Err(invalid("rxmer.source_designer.explicit_values"));
            };
            let values = super::source::native_values(&record, readings_db)?;
            let count = values.len();
            let mut materialized = record.request.clone();
            materialized.values = SyntheticRxmerValues::Samples {
                readings_db: values,
            };
            let header_len = capture.original_bytes().len() - capture.raw_readings().len();
            let raw_header = capture.original_bytes()[..header_len].to_vec();
            Self::encode_readings(
                &materialized,
                raw_header,
                usize::from(materialized.first_active_subcarrier),
                count,
                &std::collections::BTreeSet::new(),
            )?
        } else {
            Self::design(&record.request, &record.recipe)?
        };
        designed.design = Some(Box::new(record));
        Ok(designed)
    }

    /// Applies the actual exported readings as an explicit synthetic session target.
    ///
    /// # Arguments
    /// * `document` - Existing synthetic configuration; all other fields are retained.
    ///
    /// # Returns
    /// A new fully validated configuration with one single-source RxMER selection.
    /// Null/outside positions stay null. This is synthetic admission, not a claim
    /// that a measured CMTS capture has a complete association.
    ///
    /// # Errors
    /// Rejects grid mismatch, uncovered scheduled carriers, incompatible channel or
    /// Pre-Eq combinations and existing configuration failures before publication.
    pub fn apply_to_configuration(
        &self,
        document: &ConfigurationDocument,
    ) -> ApiResult<ConfigurationDocument> {
        let (configuration, _) = document.prepare()?;
        let selected = document
            .presets
            .iter()
            .find(|preset| preset.id == document.selected_preset)
            .ok_or_else(|| invalid("synthetic_rxmer.configuration"))?;
        let header = self.capture.header();
        let numerology = configuration.us_configuration.waveform().numerology();
        if u32::from(header.subcarrier_spacing_khz) * HERTZ_PER_KILOHERTZ != numerology.spacing_hz()
            || header.subcarrier_zero_hz != selected.channel.subcarrier_zero_hz
        {
            return Err(invalid("synthetic_rxmer.configuration_grid"));
        }
        let mut readings = vec![None; numerology.fft_len()];
        let first = usize::from(header.first_active_subcarrier);
        let end = first + self.capture.readings_db().len();
        readings
            .get_mut(first..end)
            .ok_or_else(|| invalid("synthetic_rxmer.configuration_grid"))?
            .copy_from_slice(self.capture.readings_db());
        let mut candidate = document.clone();
        candidate.simulation.synthetic_rxmer = Some(RxmerSelectionDocument {
            sources: vec![RxmerDocument {
                id: DESIGNED_SOURCE_ID,
                mer_db: readings,
            }],
            policy: "single".into(),
            offsets: None,
        });
        candidate.validate()?;
        Ok(candidate)
    }
}

impl Record {
    /// Parses the existing design envelope and validates any source-bound identity.
    /// # Arguments
    /// * `input` - Size-bounded, versioned Designer JSON.
    /// # Returns
    /// Its unmodified request, recipe and optional source witness.
    /// # Errors
    /// Input limits, unsupported formats, malformed JSON or invalid bindings.
    pub(super) fn parse(input: &str) -> ApiResult<Self> {
        if input.len() > MAX_SYNTHETIC_RXMER_REQUEST_BYTES {
            return Err(limit("synthetic_rxmer.design_bytes"));
        }
        let record: Self = serde_json::from_str(input)?;
        if record.format != DESIGN_FORMAT || record.schema_version != DESIGN_SCHEMA_VERSION {
            return Err(docsis_ofdma::api::PhyError::Unsupported {
                field: "synthetic_rxmer.design_version",
            }
            .into());
        }
        if let Some(source) = &record.source {
            source.validate(&record.request)?;
        }
        Ok(record)
    }

    /// Creates an editable individual-source request with an identity recipe.
    /// # Arguments
    /// * `request`, `source` - Current baseline and verified source identity.
    /// # Returns
    /// The versioned record without applying or accumulating effects.
    pub(super) fn bound(request: SyntheticRxmerRequest, source: super::source::Binding) -> Self {
        Self {
            format: DESIGN_FORMAT.to_owned(),
            schema_version: DESIGN_SCHEMA_VERSION,
            request,
            recipe: RxmerRecipe::default(),
            source: Some(source),
        }
    }
}
