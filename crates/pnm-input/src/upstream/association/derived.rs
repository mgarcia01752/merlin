/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! A measured-plan derivative retains the original document and replaces only selected readings.
use super::{invalid, MeasuredExperiment};
use crate::{
    common::{
        constants::MAX_MEASURED_EXPERIMENT_BYTES,
        rxmer::{quantize, MISSING_VALUE},
    },
    upstream::{
        bounded_json,
        rxmer_format::MAX_DATA_BYTES,
        synthetic_rxmer::{capture_request, edited_values, source_design},
        ApiResult, RxmerCapture,
    },
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

const FORMAT: &str = "merlin.upstream.derived-measured-experiment";
const SCHEMA_VERSION: u32 = 1;
const MAX_SOURCE_EDITS: usize = crate::common::constants::MAX_CAPTURES;

/// Associates derived edits with their original measured document and baseline hash.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Derived {
    format: String,
    schema_version: merlin_api::types::SchemaVersion,
    pub(super) original_document: String,
    // The legacy struct has publicly editable fields. Detect typed mutations
    // against the admitted immutable source before exporting a derived wrapper.
    #[serde(skip)]
    base_hash: [u8; 32],
    #[serde(
        deserialize_with = "docsis_ofdma::configuration::serde_limits::bounded_vec::<_, _, MAX_SOURCE_EDITS>"
    )]
    pub(super) rxmer_edits: Vec<Edit>,
}

/// Identifies changed RxMER readings and the checksums of the original and derived captures.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Edit {
    source_id: u64,
    original_sha256: String,
    derived_sha256: String,
    // Original grid, count, raw missing markers and header all remain authoritative.
    #[serde(
        deserialize_with = "docsis_ofdma::configuration::serde_limits::bounded_vec::<_, _, MAX_DATA_BYTES>"
    )]
    readings: Vec<u8>,
}

fn base_hash(plan: &MeasuredExperiment) -> ApiResult<[u8; 32]> {
    let mut digest = Sha256::new();
    serde_json::to_writer(&mut digest, plan)?;
    Ok(digest.finalize().into())
}

fn replace_readings(original: &RxmerCapture, readings: &[u8]) -> ApiResult<RxmerCapture> {
    if original.raw_readings().len() != readings.len()
        || readings
            .iter()
            .zip(original.raw_readings())
            .any(|(&value, &source)| (value == MISSING_VALUE) != (source == MISSING_VALUE))
    {
        return Err(invalid("measured.derived_rxmer_extent_or_missing"));
    }
    let mut raw = original.original_bytes().to_vec();
    let start = raw.len() - readings.len();
    raw[start..].copy_from_slice(readings);
    RxmerCapture::from_pnm(&raw)
}

impl Derived {
    /// Resolves the persisted measured-document envelope without following nested wrappers.
    /// # Arguments
    /// * `bytes` - Complete, byte-bounded legacy or derived document.
    /// # Returns
    /// The original public plan and any separately sealed derived source witnesses.
    /// # Errors
    /// Invalid JSON, recursive/unknown formats, version or original admission failures.
    pub(super) fn parse(bytes: &[u8]) -> ApiResult<MeasuredExperiment> {
        /// Reads the format marker before attempting to decode the derived-edit envelope.
        #[derive(Deserialize)]
        struct Tag {
            format: String,
        }
        let tag: Tag = serde_json::from_slice(bytes)?;
        if tag.format != FORMAT {
            return Ok(serde_json::from_slice(bytes)?);
        }
        let mut envelope: Self = serde_json::from_slice(bytes)?;
        if envelope.schema_version != SCHEMA_VERSION || envelope.rxmer_edits.is_empty() {
            return Err(invalid("measured.derived_version_or_edits"));
        }
        // Only the original legacy shape can deserialize here; nested wrappers reject.
        let mut legacy: MeasuredExperiment = serde_json::from_str(&envelope.original_document)?;
        legacy.prepare()?;
        envelope.base_hash = base_hash(&legacy)?;
        legacy.derived = Some(envelope);
        Ok(legacy)
    }

    /// Checks the overlay against the still-current original plan.
    /// # Arguments
    /// * `plan` - Admitted public inputs, including original capture IDs.
    /// # Returns
    /// Unit when every edit selects a unique existing capture.
    /// # Errors
    /// A changed original, duplicate identity or foreign source reference.
    pub(super) fn validate_inventory(&self, plan: &MeasuredExperiment) -> ApiResult<()> {
        if self.base_hash != base_hash(plan)? {
            return Err(invalid("measured.derived_original_plan_changed"));
        }
        let sources = &plan.rxmer;
        let mut seen = BTreeSet::new();
        if self.rxmer_edits.iter().any(|edit| {
            !seen.insert(edit.source_id) || !sources.iter().any(|s| s.id == edit.source_id)
        }) {
            return Err(invalid("measured.derived_rxmer_source_id"));
        }
        Ok(())
    }

    /// Projects a checked derived capture using its unchanged original wire header.
    /// # Arguments
    /// * `id` - Original source identity.
    /// * `original` - Admitted capture with authoritative header and physical grid.
    /// # Returns
    /// A materialized derivative or None when this source was never edited.
    /// # Errors
    /// Broken source/result digest, bad extent, or changed missing-data mask.
    pub(super) fn capture(
        &self,
        id: u64,
        original: &RxmerCapture,
    ) -> ApiResult<Option<RxmerCapture>> {
        let Some(edit) = self.rxmer_edits.iter().find(|e| e.source_id == id) else {
            return Ok(None);
        };
        if original.original_sha256() != edit.original_sha256 {
            return Err(invalid("measured.derived_rxmer_original_hash"));
        }
        let derived = replace_readings(original, &edit.readings)?;
        if derived.original_sha256() != edit.derived_sha256 {
            return Err(invalid("measured.derived_rxmer_hash"));
        }
        Ok(Some(derived))
    }
}

impl MeasuredExperiment {
    /// Changes the synthetic transmission selection while retaining every capture and RxMER edit.
    ///
    /// # Arguments
    /// * `iuc` - Advertised data IUC for the explicit JSON UCD and synthetic schedule.
    /// # Returns
    /// An admitted plan using the existing source schema. A Designer derivative keeps
    /// its original capture octets and sealed derived readings, under the edited schedule.
    /// # Errors
    /// Captured UCD controls, immutable MAPs, invalid assignment, association or size.
    pub fn with_synthetic_transmit_iuc(
        &self,
        iuc: docsis_ofdma::api::IntervalUsageCode,
    ) -> ApiResult<Self> {
        self.prepare()?;
        if !self.ucd_fragments.is_empty() {
            return Err(invalid("measured.captured_ucd_assignment"));
        }
        if iuc == self.configuration.simulation.selected_iuc {
            return Ok(self.clone());
        }
        let mut candidate = self.clone();
        candidate.configuration = self.configuration.with_synthetic_transmit_iuc(iuc)?;
        candidate.original = None;
        let wrapper = candidate.derived.take();
        let updated_document = candidate.to_json()?;
        if let Some(mut wrapper) = wrapper {
            wrapper.original_document = updated_document;
            let wire = bounded_json(&wrapper, MAX_MEASURED_EXPERIMENT_BYTES)?;
            return Self::from_json(wire.as_bytes());
        }
        Self::from_json(updated_document.as_bytes())
    }

    pub(in crate::upstream) fn source_captures(
        &self,
        id: u64,
    ) -> ApiResult<(RxmerCapture, Option<RxmerCapture>)> {
        let source = self
            .rxmer
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| invalid("measured.rxmer_source_id"))?;
        let original = RxmerCapture::from_pnm(&source.bytes)?;
        let derived = self
            .derived
            .as_ref()
            .map(|plan| plan.capture(id, &original))
            .transpose()?
            .flatten();
        Ok((original, derived))
    }

    /// Opens a selected measured input, including any previously accepted derivative.
    /// # Arguments
    /// * `source_id` - Exact native RxMER source identity in this measured plan.
    /// # Returns
    /// A source-bound Designer envelope using current quarter-dB readings and immutable metadata.
    /// # Errors
    /// Rejects absent sources, unreadable source metadata, invalid witnesses or transport limits.
    pub fn rxmer_source_design(&self, source_id: u64) -> ApiResult<String> {
        let (original, derived) = self.source_captures(source_id)?;
        let current = derived.as_ref().unwrap_or(&original);
        source_design(
            capture_request(current)?,
            source_id,
            current.original_sha256(),
            Some(current),
        )
    }

    /// Derives a selected RxMER while retaining the exact original plan and capture bytes.
    /// # Arguments
    /// * `source_id` - Immutable identity of the associated individual input.
    /// * `design` - Current source-bound Designer envelope, with fixed grid and missing bins.
    /// # Returns
    /// Independently admitted plan with the selected target replaced. Reopening starts at the
    /// resulting values. Restoring original readings removes that derivative.
    /// # Errors
    /// Stale baselines, altered metadata, failed quantization, association or resource limits.
    pub fn with_rxmer_source_design(&self, source_id: u64, design: &str) -> ApiResult<Self> {
        self.prepare()?;
        let (original, derived) = self.source_captures(source_id)?;
        let current = derived.as_ref().unwrap_or(&original);
        let (readings, policy) = edited_values(
            capture_request(current)?,
            source_id,
            current.original_sha256(),
            Some(current),
            design,
        )?;
        let encoded = readings
            .into_iter()
            .map(|v| match v {
                Some(value) => quantize(value, policy)
                    .map(|r| r.byte)
                    .map_err(|_| invalid("measured.derived_rxmer_wire_range")),
                None => Ok(MISSING_VALUE),
            })
            .collect::<ApiResult<Vec<_>>>()?;
        if encoded == current.raw_readings() {
            return Ok(self.clone());
        }
        let mut wrapper = if let Some(previous) = &self.derived {
            previous.clone()
        } else {
            let original_document = match self.original_bytes() {
                Some(bytes) => std::str::from_utf8(bytes)
                    .map_err(|_| invalid("measured.original_encoding"))?
                    .to_owned(),
                None => self.to_json()?,
            };
            let current_hash = base_hash(self)?;
            let persisted: MeasuredExperiment = serde_json::from_str(&original_document)?;
            if current_hash != base_hash(&persisted)? {
                return Err(invalid("measured.derived_original_plan_changed"));
            }
            Derived {
                base_hash: current_hash,
                format: FORMAT.into(),
                schema_version: SCHEMA_VERSION,
                original_document,
                rxmer_edits: Vec::new(),
            }
        };
        wrapper.rxmer_edits.retain(|e| e.source_id != source_id);
        if encoded != original.raw_readings() {
            let updated = replace_readings(&original, &encoded)?;
            wrapper.rxmer_edits.push(Edit {
                source_id,
                original_sha256: original.original_sha256(),
                derived_sha256: updated.original_sha256(),
                readings: encoded,
            });
        }
        if wrapper.rxmer_edits.is_empty() {
            return Self::from_json(wrapper.original_document.as_bytes());
        }
        let wire = bounded_json(&wrapper, MAX_MEASURED_EXPERIMENT_BYTES)?;
        Self::from_json(wire.as_bytes())
    }
}
