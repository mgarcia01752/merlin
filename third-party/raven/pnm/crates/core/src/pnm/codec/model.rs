/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Versioned reconstruction fields, distinct from the established analysis JSON.
use crate::pnm::parser::pnm_header::PnmFormatVersion;
use crate::pnm::{
    data_type::*,
    parser::{cm_ds_ofdm_fec_summary::CodewordEntry, cm_latency_rpt::LatencySummary},
};
use serde::{Deserialize, Serialize};

/// Exact original encoded sample octets, without scaling or re-quantization.
pub type EncodedSamples = Vec<u8>;
/// Newly encoded complete binary capture; never an opaque retained input view.
pub type EncodedCapture = Vec<u8>;
/// Versioned lossless text document; not the canonical analysis JSON schema.
pub type CodecJson = String;

/// Common header identity and explicit optional time, validated by the central registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodecHeader {
    pub signature: PnmFileType,
    pub format_version: PnmFormatVersion,
    pub capture_time: Option<CaptureTime>,
}
/// Original channel and physical grid, retaining wire kHz rather than derived Hz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CarrierGrid {
    pub channel_id: ChannelId,
    pub mac_address: MacAddress,
    pub zero_frequency_hz: FrequencyHz,
    pub first_subcarrier_index: SubcarrierIdx,
    pub spacing_khz: SubcarrierSpacingKhz,
}
/// Grid-based octet/IQ measurements. The enclosing variant selects their wire meaning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GridSamples {
    pub grid: CarrierGrid,
    pub raw_samples: EncodedSamples,
}
/// Ordered constellation samples with original acquisition settings and encoded IQ.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstellationFields {
    pub channel_id: ChannelId,
    pub mac_address: MacAddress,
    pub zero_frequency_hz: FrequencyHz,
    pub modulation_order: ConstellationModulationOrder,
    pub symbol_count: SymbolCount,
    pub spacing_khz: SubcarrierSpacingKhz,
    pub raw_iq: EncodedSamples,
}
/// Independent dwell/hit counter arrays, including their encoded symmetry selection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistogramFields {
    pub mac_address: MacAddress,
    pub symmetry: HistogramSymmetry,
    pub dwell: Vec<CounterValue>,
    pub hits: Vec<CounterValue>,
}
/// Upstream coefficients plus original CMTS identity; source variant determines Q-format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpstreamFields {
    pub samples: GridSamples,
    pub cmts_mac_address: MacAddress,
}
/// Spectrum acquisition codes with unmodified signed-amplitude network octets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpectrumFields {
    pub channel_id: ChannelId,
    pub mac_address: MacAddress,
    pub first_center_hz: FrequencyHz,
    pub last_center_hz: FrequencyHz,
    pub segment_span_hz: FrequencyHz,
    pub bins_per_segment: SegmentBinCount,
    pub encoded_enbw: NoiseBandwidth,
    pub window_code: WindowFunction,
    pub raw_amplitudes: EncodedSamples,
}
/// Profile intervals reuse the authoritative core counter record, without derived totals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FecProfileFields {
    pub profile_id: ProfileId,
    pub intervals: Vec<CodewordEntry>,
}
/// Original FEC selection and ordered profile records; no synthetic header timestamp.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FecFields {
    pub channel_id: ChannelId,
    pub mac_address: MacAddress,
    pub summary_type: FecSummaryType,
    pub profiles: Vec<FecProfileFields>,
}
/// Binary scheme fields, distinct from core's analysis-oriented Serialize with derived meanings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "scheme", deny_unknown_fields, rename_all = "snake_case")]
pub enum SchemeFields {
    Range {
        modulation_code: u8,
        subcarriers: u16,
    },
    Skip {
        main_code: u8,
        skip_code: u8,
        subcarriers: u16,
    },
}
/// One compact modulation profile; no expansion, interpretation or capacity calculation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileFields {
    pub profile_id: ProfileId,
    pub schemes: Vec<SchemeFields>,
}
/// Source grid and ordered compact profiles; lengths/counts derive unambiguously from arrays.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModulationFields {
    pub grid: CarrierGrid,
    pub profiles: Vec<ProfileFields>,
}
/// Core service-flow records retain label padding, bin widths and reserved counters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LatencyFields {
    pub mac_address: MacAddress,
    pub flows: Vec<LatencySummary>,
}
/// CCAP major-2 metadata includes all padded octets; no Boolean inference for PreEq.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CmtsFields {
    pub if_index: u32,
    pub ccap_id_raw: Vec<u8>,
    pub rpd_id: MacAddress,
    pub rpd_port: u8,
    pub cm_mac_address: MacAddress,
    pub averages: u16,
    pub pre_eq_raw: u8,
    pub zero_frequency_hz: FrequencyHz,
    pub first_subcarrier_index: SubcarrierIdx,
    pub spacing_khz: SubcarrierSpacingKhz,
    pub raw_samples: EncodedSamples,
}
/// Lossless reconstruction discriminators are exact central registry tags, not analysis labels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "fields", deny_unknown_fields)]
pub enum MeasurementFields {
    #[serde(rename = "PNN4")]
    RxMer(GridSamples),
    #[serde(rename = "PNN2")]
    ChannelEstimate(GridSamples),
    #[serde(rename = "PNN3")]
    Constellation(ConstellationFields),
    #[serde(rename = "PNN5")]
    Histogram(HistogramFields),
    #[serde(rename = "PNN6")]
    UpstreamCurrent(UpstreamFields),
    #[serde(rename = "PNN7")]
    UpstreamLast(UpstreamFields),
    #[serde(rename = "PNN8")]
    Fec(FecFields),
    #[serde(rename = "PNN9")]
    Spectrum(SpectrumFields),
    #[serde(rename = "PNN10")]
    Modulation(ModulationFields),
    #[serde(rename = "PNN105")]
    Cmts(CmtsFields),
    #[serde(rename = "LLD01")]
    Latency(LatencyFields),
}
impl MeasurementFields {
    /// Reports the expected registry tag for cross-checking header/body consistency.
    /// # Returns
    /// Stable format tag, without identifying files independently of core.
    pub fn file_type(&self) -> &'static str {
        match self {
            Self::RxMer(_) => "PNN4",
            Self::ChannelEstimate(_) => "PNN2",
            Self::Constellation(_) => "PNN3",
            Self::Histogram(_) => "PNN5",
            Self::UpstreamCurrent(_) => "PNN6",
            Self::UpstreamLast(_) => "PNN7",
            Self::Fec(_) => "PNN8",
            Self::Spectrum(_) => "PNN9",
            Self::Modulation(_) => "PNN10",
            Self::Cmts(_) => "PNN105",
            Self::Latency(_) => "LLD01",
        }
    }
}
