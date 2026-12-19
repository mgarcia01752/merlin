/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! CMTS association and raw provenance over the shared RxMER arithmetic kernel.
use crate::pnm::analysis::common::rxmer::{
    self as math, AggregatePoint, AggregationGrid, Readings, RxMerAnalysisError,
};
use crate::pnm::{
    data_type::{units::HZ_PER_KHZ, CaptureTime, FrequencyHz, MacAddress, SubcarrierIdx},
    parser::{cmts_us_ofdma_rxmer::CmtsUsOfdmaRxMer, pnm_header::HasPnmHeader},
};
use serde::Serialize;

/// Exact association/settings required before combining upstream probe captures.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct GroupKey {
    #[serde(serialize_with = "crate::pnm::data_type::serialize_mac")]
    pub mac_address: MacAddress,
    pub ccap_id: String,
    #[serde(serialize_with = "crate::pnm::data_type::serialize_mac")]
    pub rpd_id: MacAddress,
    pub rpd_port: u8,
    pub if_index: u32,
    pub major_version: u8,
    pub minor_version: u8,
    pub zero_frequency_hz: FrequencyHz,
    pub first_active_subcarrier_index: SubcarrierIdx,
    pub spacing_hz: FrequencyHz,
    pub sample_count: usize,
    pub number_of_averages: u16,
    pub pre_eq_raw: u8,
}
/// Full raw input/provenance; filename is display-only and never an association key.
#[derive(Debug, Clone, Serialize)]
pub struct Source {
    pub name: String,
    pub capture_time: CaptureTime,
    pub source_sha256: String,
    pub ccap_id_raw: Vec<u8>,
    pub raw_rxmer_quarter_db: Vec<u8>,
}
/// Owned upstream observation; raw values remain exact, including 0xff holes.
#[derive(Debug, Clone)]
pub struct Series {
    pub key: GroupKey,
    pub source: Source,
}
impl Series {
    /// Copies a validated upstream probe observation without assigning a CM channel ID.
    ///
    /// # Arguments
    /// * `capture` - Native PNN105 major-2 decode with validated frequency arithmetic.
    /// * `name` - Display/provenance label, never parsed for identity or time.
    /// * `source_sha256` - Caller-computed hash of the complete original binary.
    /// # Returns
    /// Owned key/raw samples and original CCAP padding; no averaging is performed.
    /// # Errors
    /// Rejects empty observations, absent time or malformed provenance hashes.
    pub fn from_capture(
        capture: &CmtsUsOfdmaRxMer<'_>,
        name: String,
        source_sha256: String,
    ) -> Result<Self, RxMerAnalysisError> {
        if capture.raw_values().is_empty()
            || source_sha256.len() != 64
            || !source_sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(RxMerAnalysisError(
                "CMTS aggregation requires samples and an original binary SHA-256.",
            ));
        }
        let metadata = capture.metadata();
        let version = capture.format_version();
        let capture_time = capture
            .capture_time()
            .ok_or(RxMerAnalysisError("CMTS RxMER has no capture epoch."))?;
        Ok(Self {
            key: GroupKey {
                mac_address: metadata.cm_mac_address,
                ccap_id: metadata.ccap_id.into(),
                rpd_id: metadata.rpd_id,
                rpd_port: metadata.rpd_port,
                if_index: metadata.if_index,
                major_version: version.major,
                minor_version: version.minor,
                zero_frequency_hz: metadata.subcarrier_zero_frequency_hz,
                first_active_subcarrier_index: metadata.first_active_subcarrier_index,
                spacing_hz: u32::from(metadata.subcarrier_spacing_khz) * HZ_PER_KHZ,
                sample_count: capture.raw_values().len(),
                number_of_averages: metadata.number_of_averages,
                pre_eq_raw: metadata.pre_eq_raw,
            },
            source: Source {
                name,
                capture_time,
                source_sha256,
                ccap_id_raw: metadata.ccap_id_raw.to_vec(),
                raw_rxmer_quarter_db: capture.raw_values().to_vec(),
            },
        })
    }
}
/// Full-resolution upstream statistics, with distinct identity and every raw source.
#[derive(Debug, Clone, Serialize)]
pub struct CmtsRxMerAggregate {
    pub analysis_type: &'static str,
    pub average_method: &'static str,
    pub group: GroupKey,
    pub sources: Vec<Source>,
    pub points: Vec<AggregatePoint>,
}
impl CmtsRxMerAggregate {
    /// Aggregates compatible upstream captures through the same arithmetic owner as DS.
    ///
    /// # Arguments
    /// * `captures` - Deduplicated observations with equal complete upstream keys.
    /// # Returns
    /// Epoch/name-ordered provenance and equal-weight dB min/mean/max, preserving holes.
    /// # Errors
    /// Rejects empty/mismatched groups, sample lengths, invalid spacing or overflow.
    pub fn calculate(captures: &[&Series]) -> Result<Self, RxMerAnalysisError> {
        let first = captures
            .first()
            .ok_or(RxMerAnalysisError("No CMTS RxMER captures selected."))?;
        if captures.iter().any(|capture| capture.key != first.key) {
            return Err(RxMerAnalysisError("CMTS captures must match CM, CCAP, RPD, interface, grid, format and probe settings."));
        }
        let mut ordered = captures.to_vec();
        ordered.sort_by(|left, right| {
            (left.source.capture_time, &left.source.name)
                .cmp(&(right.source.capture_time, &right.source.name))
        });
        let readings: Vec<_> = ordered
            .iter()
            .map(|series| Readings::QuarterDb(&series.source.raw_rxmer_quarter_db))
            .collect();
        let key = &first.key;
        let points = math::calculate(
            AggregationGrid {
                zero_frequency_hz: key.zero_frequency_hz,
                first_index: key.first_active_subcarrier_index,
                spacing_hz: key.spacing_hz,
                sample_count: key.sample_count,
            },
            &readings,
        )?;
        Ok(Self {
            analysis_type: "cmts_upstream_rxmer_min_avg_max",
            average_method: "arithmetic_db_valid_readings",
            group: key.clone(),
            sources: ordered.iter().map(|series| series.source.clone()).collect(),
            points,
        })
    }
}
