/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Export one accepted input source, independently of the simulation, viewport or playback.
use super::{
    bounded_json, invalid, source::synthetic_source, ApiResult, RxmerCapture,
    SyntheticRxmerCapture, SyntheticRxmerValues, MAX_ARTIFACT_BYTES, NORMATIVE_SOURCE,
};
use crate::{
    common::constants::HERTZ_PER_KILOHERTZ,
    rxmer_export::{save_binary_pair, ExportError, ExportSummary},
    upstream::{rxmer_format::fft_len, MeasuredExperiment},
};
use docsis_ofdma::api::ConfigurationDocument;
use serde::Serialize;
use serde_json::{json, Value};
use std::{path::Path, sync::atomic::AtomicBool};

/// One immutable accepted-source PNM and its bounded, versioned provenance sidecar.
#[derive(Clone, Debug)]
pub struct ConfiguredRxmerExport {
    binary: Box<[u8]>,
    sidecar: Box<str>,
}

impl ConfiguredRxmerExport {
    /// Selects the accepted original or materialized derivative by native source identity.
    ///
    /// # Arguments
    /// * `plan` - Measured association with original capture bytes and any accepted edits.
    /// * `source_id` - One individual input, independent of playback and grant selection.
    /// # Returns
    /// Complete original-header PNM and provenance. No capture or receiver run takes place.
    /// # Errors
    /// Rejects invalid associations, foreign IDs and inconsistent derivative witnesses.
    pub fn from_measured(plan: &MeasuredExperiment, source_id: u64) -> ApiResult<Self> {
        let (config, _) = plan.prepare()?;
        let (original, derivative) = plan.source_captures(source_id)?;
        let capture = derivative.as_ref().unwrap_or(&original);
        let original_hash = original.original_sha256();
        let evidence = &plan.association.adapter_evidence;
        // The binary has no origin bit. A declaration for a different source cannot
        // classify this one. Other free-form provenance remains verbatim for inspection.
        let declared_synthetic = evidence.starts_with("MERLIN synthetic CCAP-OSSI ")
            && evidence.contains(&format!("SHA-256 {original_hash}"));
        let provenance = json!({
            "origin": if declared_synthetic { "synthetic" } else { "unspecified" },
            "source_kind": if derivative.is_some() { "derived_pnm" } else { "original_pnm" },
            "original_sha256": original_hash, "active_input_sha256": capture.original_sha256(),
            "adapter_evidence": evidence, "metadata_origin": "retained_capture_header",
            "requested_readings_basis": "accepted_quarter_db_input"
        });
        let conversion = ExportSummary {
            captures: 1,
            samples: capture.raw_readings().len(),
            missing: capture
                .readings_db()
                .iter()
                .filter(|reading| reading.is_none())
                .count(),
            bytes: capture.original_bytes().len(),
            ..Default::default()
        };
        Self::materialize(
            source_id,
            capture,
            capture.readings_db(),
            config.us_configuration.excluded(),
            &conversion,
            provenance,
        )
    }

    /// Encodes the materialized dB/null values of one native synthetic source.
    ///
    /// # Arguments
    /// * `document` - Admitted native configuration with a synthetic RxMER target.
    /// * `source_id` - Stable source identity within the selected target.
    /// # Returns
    /// Quarter-dB PNM with the existing synthetic header defaults and conversion statistics.
    /// # Errors
    /// A missing source, inconsistent grid or unrepresentable reading is rejected.
    pub fn from_configuration(document: &ConfigurationDocument, source_id: u64) -> ApiResult<Self> {
        let (config, _) = document.prepare()?;
        let (request, source_hash) = synthetic_source(document, source_id)?;
        let generated = SyntheticRxmerCapture::generate(&request)?;
        let SyntheticRxmerValues::Samples { readings_db } = &request.values else {
            return Err(invalid("rxmer.export.materialized_source"));
        };
        let provenance = json!({
            "origin":"synthetic", "source_kind":"materialized_model", "original_sha256":null,
            "active_input_sha256":source_hash, "metadata_origin":"merlin_synthetic_model_defaults",
            "synthetic_default_fields":["capture_time_epoch_seconds","if_index","ccap_id","rpd_id","rpd_port","number_of_averages","pre_eq_enabled"],
            "requested_readings_basis":"accepted_native_db", "range_policy":request.range_policy
        });
        Self::materialize(
            source_id,
            generated.capture(),
            readings_db,
            config.us_configuration.excluded(),
            &generated.conversion,
            provenance,
        )
    }

    fn materialize(
        source_id: u64,
        capture: &RxmerCapture,
        requested: &[Option<f64>],
        excluded: &[usize],
        conversion: &ExportSummary,
        source: Value,
    ) -> ApiResult<Self> {
        const EXPORT_SCHEMA_VERSION: u32 = 1;
        let header = capture.header();
        let spacing = u32::from(header.subcarrier_spacing_khz) * HERTZ_PER_KILOHERTZ;
        let fft = fft_len(header.subcarrier_spacing_khz)
            .ok_or_else(|| invalid("rxmer.export.spacing"))?;
        /// Records the source, normative format and reference plane of a configured RxMER export.
        #[derive(Serialize)]
        struct Manifest<'source> {
            format: &'static str,
            schema_version: merlin_api::types::SchemaVersion,
            normative_source: &'static str,
            reference_plane: &'static str,
            measurement_performed_by_export: bool,
            source_id: String,
            #[serde(flatten)]
            source: Value,
            header: &'source crate::upstream::RxmerHeader,
            ccap_id_text: Option<&'source str>,
            pre_eq_enabled: Option<bool>,
            fft_length: usize,
            spacing_hz: docsis_ofdma::api::rf::CarrierSpacingHz,
            carrier_count: usize,
            excluded_physical_carriers: &'source [usize],
            requested_readings_db: &'source [Option<f64>],
            readings_db: &'source [Option<f64>],
            raw_readings: &'source [u8],
            binary_sha256: String,
            binary_byte_count: usize,
            conversion: &'source ExportSummary,
        }
        let sidecar = Manifest {
            format: "merlin.upstream.configured-rxmer-export",
            schema_version: EXPORT_SCHEMA_VERSION,
            normative_source: NORMATIVE_SOURCE,
            reference_plane: "configured_cmts_rxmer_input",
            measurement_performed_by_export: false,
            source_id: source_id.to_string(),
            source,
            header,
            ccap_id_text: capture.ccap_id_text(),
            pre_eq_enabled: capture.pre_eq_enabled(),
            fft_length: fft,
            spacing_hz: spacing,
            carrier_count: capture.raw_readings().len(),
            excluded_physical_carriers: excluded,
            requested_readings_db: requested,
            readings_db: capture.readings_db(),
            raw_readings: capture.raw_readings(),
            binary_sha256: capture.original_sha256(),
            binary_byte_count: capture.original_bytes().len(),
            conversion,
        };
        Ok(Self {
            binary: capture.original_bytes().into(),
            sidecar: bounded_json(&sidecar, MAX_ARTIFACT_BYTES)?.into_boxed_str(),
        })
    }

    /// Borrows the complete standard PNM independently of any original input lifetime.
    /// # Returns
    /// Immutable header and exact contiguous physical reading octets.
    pub fn binary(&self) -> &[u8] {
        &self.binary
    }

    /// Borrows the paired provenance and conversion record.
    /// # Returns
    /// Bounded UTF-8 JSON whose digest describes this artifact's binary.
    pub fn sidecar(&self) -> &str {
        &self.sidecar
    }

    /// Publishes the binary and its `.merlin.json` sibling through guarded staging.
    /// # Arguments
    /// * `destination` - Explicit path whose parent exists. Both final names must be new.
    /// * `cancel` - Cooperative cancellation checked before publication.
    /// # Returns
    /// Unit once both artifacts have been published.
    /// # Errors
    /// Cancellation, collisions or I/O failures produce a structured export error.
    pub fn save(&self, destination: &Path, cancel: &AtomicBool) -> Result<(), ExportError> {
        save_binary_pair(
            destination,
            self.binary(),
            self.sidecar().as_bytes(),
            cancel,
        )
    }
}
