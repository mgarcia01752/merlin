/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Checked big-endian output. Field sequences follow the pinned codec evidence matrix.
use super::{error, model::*, CodecDocument};
use crate::{
    diagnostic::{ErrorCode, ParseError},
    pnm::parser::{
        pnm_file_type::{identify, HeaderLayout, PnmDecoderKind},
        pnm_header::PnmHeader,
    },
};

// CCAP-OSSI I18 Table 410 / I02 Table 411: padded identifier width in octets.
const CCAP_IDENTIFIER_BYTES: usize = 256;
// CM-OSSI I27 D.2.1.7 / I13 D.2.1.7: verified binary scheme discriminators.
// A profile prefixes its schemes with an octet ID and a two-octet byte length.
const PROFILE_HEADER_BYTES: usize = 3;
const RANGE_SCHEME: u8 = 0;
const SKIP_SCHEME: u8 = 1;

type Result<T> = std::result::Result<T, ParseError>;
struct Writer {
    bytes: EncodedCapture,
    maximum: usize,
}
impl Writer {
    fn bytes(&mut self, bytes: &[u8]) -> Result<()> {
        let length = self
            .bytes
            .len()
            .checked_add(bytes.len())
            .ok_or_else(|| error(ErrorCode::ArithmeticOverflow, "output_bytes"))?;
        if length > self.maximum {
            return Err(error(ErrorCode::LimitExceeded, "output_bytes"));
        }
        self.bytes
            .try_reserve(bytes.len())
            .map_err(|_| error(ErrorCode::LimitExceeded, "output_bytes"))?;
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }
    fn u8(&mut self, value: u8) -> Result<()> {
        self.bytes(&[value])
    }
    fn u16(&mut self, value: u16) -> Result<()> {
        self.bytes(&value.to_be_bytes())
    }
    fn u32(&mut self, value: u32) -> Result<()> {
        self.bytes(&value.to_be_bytes())
    }
    fn u64(&mut self, value: u64) -> Result<()> {
        self.bytes(&value.to_be_bytes())
    }
    fn count8(&mut self, count: usize, field: &'static str) -> Result<()> {
        self.u8(count
            .try_into()
            .map_err(|_| error(ErrorCode::LimitExceeded, field))?)
    }
    fn count16(&mut self, count: usize, field: &'static str) -> Result<()> {
        self.u16(
            count
                .try_into()
                .map_err(|_| error(ErrorCode::LimitExceeded, field))?,
        )
    }
    fn count32(&mut self, count: usize, field: &'static str) -> Result<()> {
        self.u32(
            count
                .try_into()
                .map_err(|_| error(ErrorCode::LimitExceeded, field))?,
        )
    }
    fn payload(&mut self, bytes: &[u8]) -> Result<()> {
        self.count32(bytes.len(), "data_length")?;
        self.bytes(bytes)
    }
    fn grid_tail(&mut self, grid: &CarrierGrid) -> Result<()> {
        self.u32(grid.zero_frequency_hz)?;
        self.u16(grid.first_subcarrier_index)?;
        self.u8(grid.spacing_khz)
    }
    fn grid(&mut self, grid: &CarrierGrid) -> Result<()> {
        self.u8(grid.channel_id)?;
        self.bytes(&grid.mac_address)?;
        self.grid_tail(grid)
    }
    fn counters(&mut self, values: &[u32]) -> Result<()> {
        self.count32(
            values
                .len()
                .checked_mul(std::mem::size_of::<u32>())
                .ok_or_else(|| error(ErrorCode::ArithmeticOverflow, "counter_bytes"))?,
            "counter_bytes",
        )?;
        for value in values {
            self.u32(*value)?;
        }
        Ok(())
    }
}
pub(super) fn encode(document: &CodecDocument, maximum: usize) -> Result<EncodedCapture> {
    let descriptor = identify(document.header.signature)
        .ok_or_else(|| error(ErrorCode::UnsupportedType, "file_type"))?;
    let layout = descriptor
        .layout
        .ok_or_else(|| error(ErrorCode::UnsupportedLayout, "header_layout"))?;
    if descriptor.decoder == PnmDecoderKind::Unsupported {
        return Err(error(ErrorCode::UnsupportedDecoder, "file_type"));
    }
    if descriptor.tag != document.measurement.file_type() {
        return Err(error(ErrorCode::InvalidField, "codec_kind"));
    }
    if document.header.capture_time.is_some() != (layout == HeaderLayout::WithCaptureTime) {
        return Err(error(ErrorCode::InvalidField, "capture_time"));
    }
    let mut writer = Writer {
        bytes: Vec::new(),
        maximum,
    };
    writer.bytes(&document.header.signature)?;
    writer.u8(document.header.format_version.major)?;
    writer.u8(document.header.format_version.minor)?;
    if let Some(time) = document.header.capture_time {
        writer.u32(time)?;
    }
    PnmHeader::from_bytes(&writer.bytes)?;
    match &document.measurement {
        MeasurementFields::RxMer(capture) | MeasurementFields::ChannelEstimate(capture) => {
            writer.grid(&capture.grid)?;
            writer.payload(&capture.raw_samples)?;
        }
        MeasurementFields::Constellation(capture) => {
            writer.u8(capture.channel_id)?;
            writer.bytes(&capture.mac_address)?;
            writer.u32(capture.zero_frequency_hz)?;
            writer.u16(capture.modulation_order)?;
            writer.u16(capture.symbol_count)?;
            writer.u8(capture.spacing_khz)?;
            writer.payload(&capture.raw_iq)?;
        }
        MeasurementFields::Histogram(capture) => {
            writer.bytes(&capture.mac_address)?;
            writer.u8(capture.symmetry)?;
            writer.counters(&capture.dwell)?;
            writer.counters(&capture.hits)?;
        }
        MeasurementFields::UpstreamCurrent(capture) | MeasurementFields::UpstreamLast(capture) => {
            let grid = &capture.samples.grid;
            writer.u8(grid.channel_id)?;
            writer.bytes(&grid.mac_address)?;
            writer.bytes(&capture.cmts_mac_address)?;
            writer.grid_tail(grid)?;
            writer.payload(&capture.samples.raw_samples)?;
        }
        MeasurementFields::Fec(capture) => {
            writer.u8(capture.channel_id)?;
            writer.bytes(&capture.mac_address)?;
            writer.u8(capture.summary_type)?;
            writer.count8(capture.profiles.len(), "profile_count")?;
            for profile in &capture.profiles {
                writer.u8(profile.profile_id)?;
                writer.count16(profile.intervals.len(), "interval_count")?;
                for record in &profile.intervals {
                    writer.u32(record.timestamp)?;
                    writer.u32(record.total_codewords)?;
                    writer.u32(record.corrected)?;
                    writer.u32(record.uncorrectable)?;
                }
            }
        }
        MeasurementFields::Spectrum(capture) => {
            writer.u8(capture.channel_id)?;
            writer.bytes(&capture.mac_address)?;
            writer.u32(capture.first_center_hz)?;
            writer.u32(capture.last_center_hz)?;
            writer.u32(capture.segment_span_hz)?;
            writer.u16(capture.bins_per_segment)?;
            writer.u16(capture.encoded_enbw)?;
            writer.u16(capture.window_code)?;
            writer.payload(&capture.raw_amplitudes)?;
        }
        MeasurementFields::Modulation(capture) => {
            writer.u8(capture.grid.channel_id)?;
            writer.bytes(&capture.grid.mac_address)?;
            writer.count8(capture.profiles.len(), "profile_count")?;
            writer.grid_tail(&capture.grid)?;
            let profile_bytes = capture.profiles.iter().try_fold(0usize, |total, profile| {
                let size = schemes_bytes(&profile.schemes)?;
                total
                    .checked_add(PROFILE_HEADER_BYTES)
                    .and_then(|value| value.checked_add(size))
                    .ok_or_else(|| error(ErrorCode::ArithmeticOverflow, "profile_data_length"))
            })?;
            writer.count32(profile_bytes, "profile_data_length")?;
            for profile in &capture.profiles {
                writer.u8(profile.profile_id)?;
                writer.count16(schemes_bytes(&profile.schemes)?, "profile_length")?;
                for scheme in &profile.schemes {
                    match scheme {
                        SchemeFields::Range {
                            modulation_code,
                            subcarriers,
                        } => {
                            writer.u8(RANGE_SCHEME)?;
                            writer.u8(*modulation_code)?;
                            writer.u16(*subcarriers)?;
                        }
                        SchemeFields::Skip {
                            main_code,
                            skip_code,
                            subcarriers,
                        } => {
                            writer.u8(SKIP_SCHEME)?;
                            writer.u8(*main_code)?;
                            writer.u8(*skip_code)?;
                            writer.u16(*subcarriers)?;
                        }
                    }
                }
            }
        }

        MeasurementFields::Cmts(capture) => {
            if capture.ccap_id_raw.len() != CCAP_IDENTIFIER_BYTES {
                return Err(error(ErrorCode::LengthMismatch, "ccap_id_raw"));
            }
            writer.u32(capture.if_index)?;
            writer.bytes(&capture.ccap_id_raw)?;
            writer.bytes(&capture.rpd_id)?;
            writer.u8(capture.rpd_port)?;
            writer.bytes(&capture.cm_mac_address)?;
            writer.u16(capture.averages)?;
            writer.u8(capture.pre_eq_raw)?;
            writer.u32(capture.zero_frequency_hz)?;
            writer.u16(capture.first_subcarrier_index)?;
            writer.u8(capture.spacing_khz)?;
            writer.payload(&capture.raw_samples)?;
        }
        MeasurementFields::Latency(capture) => {
            writer.bytes(&capture.mac_address)?;
            writer.count8(capture.flows.len(), "flow_count")?;
            for flow in &capture.flows {
                writer.u32(flow.sf_id)?;
                writer.bytes(&flow.sf_label_bytes)?;
                writer.count8(flow.bin_edges_hundredths_ms.len(), "bin_edges")?;
                for edge in &flow.bin_edges_hundredths_ms {
                    writer.u16(*edge)?;
                }
                writer.count16(flow.snapshots.len(), "snapshot_count")?;
                writer.u32(flow.first_snapshot_start_timestamp)?;
                for snapshot in &flow.snapshots {
                    if snapshot.bin_counts.len() != flow.bin_edges_hundredths_ms.len() + 1 {
                        return Err(error(ErrorCode::LengthMismatch, "bin_counts"));
                    }
                    writer.u32(snapshot.snapshot_end_timestamp)?;
                    for count in &snapshot.bin_counts {
                        writer.u64(*count)?;
                    }
                    for count in [
                        snapshot.max_latency_us,
                        snapshot.num_histogram_updates,
                        snapshot.sanctioned_pkts,
                        snapshot.dropped_pkts,
                        snapshot.total_ect0_pkts,
                        snapshot.reserved,
                        snapshot.total_ect1_pkts,
                        snapshot.ce_marked_ect1_pkts,
                    ] {
                        writer.u32(count)?;
                    }
                }
            }
        }
    }
    Ok(writer.bytes)
}

// I27 D.2.1.7: Range is tag/code/count (4 bytes); Skip adds a second code (5).
fn schemes_bytes(schemes: &[SchemeFields]) -> Result<usize> {
    schemes.iter().try_fold(0usize, |total, scheme| {
        let width = match scheme {
            SchemeFields::Range { .. } => 4,
            SchemeFields::Skip { .. } => 5,
        };
        total
            .checked_add(width)
            .ok_or_else(|| error(ErrorCode::ArithmeticOverflow, "profile_length"))
    })
}
