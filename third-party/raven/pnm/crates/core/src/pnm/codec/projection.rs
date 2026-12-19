/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Copy validated native wire fields once into the owned reconstruction document.
use super::model::*;
use crate::pnm::parser::{
    cm_ds_ofdm_modulation_profile::ModulationScheme, pnm_file::DecodedPnm, pnm_header::HasPnmHeader,
};

pub(super) fn fields(decoded: &DecodedPnm<'_>) -> MeasurementFields {
    match decoded {
        DecodedPnm::RxMer(capture) => MeasurementFields::RxMer(GridSamples {
            grid: CarrierGrid {
                channel_id: capture.channel_id,
                mac_address: capture.mac_address,
                zero_frequency_hz: capture.subcarrier_zero_frequency_hz,
                first_subcarrier_index: capture.first_active_subcarrier_index,
                spacing_khz: capture.subcarrier_spacing_khz,
            },
            raw_samples: capture.raw_values().to_vec(),
        }),
        DecodedPnm::ChannelEstimate(capture) => MeasurementFields::ChannelEstimate(GridSamples {
            grid: CarrierGrid {
                channel_id: capture.channel_id,
                mac_address: capture.mac_address,
                zero_frequency_hz: capture.subcarrier_zero_frequency_hz,
                first_subcarrier_index: capture.first_active_subcarrier_index,
                spacing_khz: capture.subcarrier_spacing_khz,
            },
            raw_samples: capture.raw_iq().to_vec(),
        }),
        DecodedPnm::ConstellationDisplay(capture) => {
            MeasurementFields::Constellation(ConstellationFields {
                channel_id: capture.channel_id,
                mac_address: capture.mac_address,
                zero_frequency_hz: capture.subcarrier_zero_frequency_hz,
                modulation_order: capture.actual_modulation_order,
                symbol_count: capture.num_sample_symbols,
                spacing_khz: capture.subcarrier_spacing_khz,
                raw_iq: capture.raw_iq().to_vec(),
            })
        }
        DecodedPnm::Histogram(capture) => MeasurementFields::Histogram(HistogramFields {
            mac_address: capture.mac_address,
            symmetry: capture.symmetry,
            dwell: capture.dwell_counts().collect(),
            hits: capture.hit_counts().collect(),
        }),
        DecodedPnm::UpstreamPreEqualization(capture) => {
            let fields = UpstreamFields {
                samples: GridSamples {
                    grid: CarrierGrid {
                        channel_id: capture.channel_id,
                        mac_address: capture.mac_address,
                        zero_frequency_hz: capture.subcarrier_zero_frequency_hz,
                        first_subcarrier_index: capture.first_active_subcarrier_index,
                        spacing_khz: capture.subcarrier_spacing_khz,
                    },
                    raw_samples: capture.raw_iq().to_vec(),
                },
                cmts_mac_address: capture.cmts_mac_address,
            };
            if capture.pnm_header().descriptor().kind
                == crate::pnm::parser::pnm_file_type::PnmFileKind::UpstreamPreEqualizationLastUpdate
            {
                MeasurementFields::UpstreamLast(fields)
            } else {
                MeasurementFields::UpstreamCurrent(fields)
            }
        }
        DecodedPnm::FecSummary(capture) => MeasurementFields::Fec(FecFields {
            channel_id: capture.channel_id,
            mac_address: capture.mac_address,
            summary_type: capture.summary_type,
            profiles: capture
                .fec_summary_data
                .iter()
                .map(|profile| FecProfileFields {
                    profile_id: profile.profile_id,
                    intervals: profile.entries().collect(),
                })
                .collect(),
        }),
        DecodedPnm::SpectrumAnalysis(capture) => MeasurementFields::Spectrum(SpectrumFields {
            channel_id: capture.channel_id,
            mac_address: capture.mac_address,
            first_center_hz: capture.first_segment_center_frequency,
            last_center_hz: capture.last_segment_center_frequency,
            segment_span_hz: capture.segment_frequency_span,
            bins_per_segment: capture.num_bins_per_segment,
            encoded_enbw: capture.equivalent_noise_bandwidth,
            window_code: capture.window_function,
            raw_amplitudes: capture.raw_values().to_vec(),
        }),
        DecodedPnm::ModulationProfile(capture) => MeasurementFields::Modulation(ModulationFields {
            grid: CarrierGrid {
                channel_id: capture.channel_id,
                mac_address: capture.mac_address,
                zero_frequency_hz: capture.subcarrier_zero_frequency_hz,
                first_subcarrier_index: capture.first_active_subcarrier_index,
                spacing_khz: capture.subcarrier_spacing_khz,
            },
            profiles: capture
                .profiles
                .iter()
                .map(|profile| ProfileFields {
                    profile_id: profile.profile_id,
                    schemes: profile
                        .schemes
                        .iter()
                        .map(|scheme| match *scheme {
                            ModulationScheme::Range {
                                modulation_order,
                                num_subcarriers,
                            } => SchemeFields::Range {
                                modulation_code: modulation_order,
                                subcarriers: num_subcarriers,
                            },
                            ModulationScheme::Skip {
                                main_modulation_order,
                                skip_modulation_order,
                                num_subcarriers,
                            } => SchemeFields::Skip {
                                main_code: main_modulation_order,
                                skip_code: skip_modulation_order,
                                subcarriers: num_subcarriers,
                            },
                        })
                        .collect(),
                })
                .collect(),
        }),
        DecodedPnm::LatencyReport(capture) => MeasurementFields::Latency(LatencyFields {
            mac_address: capture.mac_address,
            flows: capture.latency_data.clone(),
        }),
        DecodedPnm::CmtsUpstreamRxMer(capture) => {
            let metadata = capture.metadata();
            MeasurementFields::Cmts(CmtsFields {
                if_index: metadata.if_index,
                ccap_id_raw: metadata.ccap_id_raw.to_vec(),
                rpd_id: metadata.rpd_id,
                rpd_port: metadata.rpd_port,
                cm_mac_address: metadata.cm_mac_address,
                averages: metadata.number_of_averages,
                pre_eq_raw: metadata.pre_eq_raw,
                zero_frequency_hz: metadata.subcarrier_zero_frequency_hz,
                first_subcarrier_index: metadata.first_active_subcarrier_index,
                spacing_khz: metadata.subcarrier_spacing_khz,
                raw_samples: capture.raw_values().to_vec(),
            })
        }
    }
}
