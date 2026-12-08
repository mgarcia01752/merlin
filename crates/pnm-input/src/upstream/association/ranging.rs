/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Offline MULPI I25 §6.4.6 management PDUs. The envelope records acquisition context absent on wire.
use super::{CaptureSource, ConfigurationPreset, Iq, UsConfiguration};
use crate::upstream::{ApiError, ApiResult};
use serde::Deserialize;
use std::collections::BTreeMap;

const MULTIPART_SLOTS: usize = 16;
const MAX_RECORDS_WITH_RETRANSMISSIONS: usize = MULTIPART_SLOTS * 2;
const MESSAGE_HEADER: usize = 23;
const MANAGEMENT_LENGTH_ORIGIN: usize = 14;
const EQ_ADJUST: u8 = 15;
const EQ_SET: u8 = 16;
const STATUS: u8 = 5;
const IQ_BYTES: usize = 4;
const RANGE_BYTES: usize = 3;
const INDEX_BITS: u32 = 12;
const INDEX_MASK: usize = (1 << INDEX_BITS) - 1;
const S1_14_SCALE: f64 = 16384.0;

/// Associates one original ranging message with its transaction and packet sequence.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    transaction: u64,
    packet: u64,
    #[serde(
        deserialize_with = "docsis_ofdma::configuration::serde_limits::bounded_vec::<_, _, {super::MAX_CAPTURE_SOURCE_BYTES}>"
    )]
    message: Vec<u8>,
}

/// Groups captured parts of a ranging transaction with its epoch in seconds.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    transaction: u64,
    epoch_seconds: u32,
    #[serde(
        deserialize_with = "docsis_ofdma::configuration::serde_limits::bounded_vec::<_, _, MAX_RECORDS_WITH_RETRANSMISSIONS>"
    )]
    parts: Vec<Record>,
}

/// Reads captured transaction metadata without asserting application or reconstructing coefficients.
pub(crate) fn capture_epoch(bytes: &[u8]) -> ApiResult<u32> {
    let group: Group =
        serde_json::from_slice(bytes).map_err(|_| docsis_ofdma::PhyError::InvalidInput {
            field: "ranging.envelope",
        })?;
    if group.parts.is_empty() {
        return Err(docsis_ofdma::PhyError::InvalidInput {
            field: "ranging.parts",
        }
        .into());
    }
    Ok(group.epoch_seconds)
}

/// Count original captured messages, including retained retransmissions.
pub(super) fn captured_parts(source: &CaptureSource) -> ApiResult<usize> {
    let group: Group = serde_json::from_slice(&source.bytes)
        .map_err(|_| failure(source.id, "ranging.envelope"))?;
    Ok(group.parts.len())
}

/// Represents a reassembled update and the original packet range from which it was decoded.
pub(super) struct Command {
    pub(super) transaction: u64,
    pub(super) epoch: u32,
    pub(super) first_packet: u64,
    pub(super) last_packet: u64,
    pub(super) values: Vec<(usize, Iq)>,
}

pub(super) fn failure(source_id: u64, field: &'static str) -> ApiError {
    ApiError::SourceAssociation { source_id, field }
}

/// Reassembles exactly one observed operation before exposing any coefficients.
/// # Arguments
/// * `source` - Local transaction envelope with exact DA-through-payload messages.
/// * `preset`, `cmts`, `us` - Admitted assignment, origin and physical grid.
/// * `set` - A SET group, otherwise an ADJUST group.
/// # Returns
/// Original transaction identity, epoch and all non-excluded coefficients in physical order.
/// # Errors
/// Reports the source and failing field for ambiguous, inconsistent or incomplete sequences.
pub(super) fn assemble(
    source: &CaptureSource,
    preset: &ConfigurationPreset,
    cmts: merlin_api::types::MacAddress,
    us: &UsConfiguration,
    set: bool,
) -> ApiResult<Command> {
    let err = |field| failure(source.id, field);
    if source.bytes.len() > super::MAX_CAPTURE_SOURCE_BYTES {
        return Err(err("ranging.envelope_size"));
    }
    let group: Group =
        serde_json::from_slice(&source.bytes).map_err(|_| err("ranging.envelope"))?;
    if group.transaction == 0 || group.parts.is_empty() {
        return Err(err("ranging.transaction"));
    }
    let mut last_packet = None;
    let mut ordered: Vec<&[u8]> = Vec::new();
    let mut total = None;
    for part in &group.parts {
        if part.transaction != group.transaction
            || part.packet == 0
            || last_packet.is_some_and(|p| p >= part.packet)
        {
            return Err(err("ranging.transaction_sequence"));
        }
        last_packet = Some(part.packet);
        let p = &part.message;
        if p.len() < MESSAGE_HEADER
            || usize::from(u16::from_be_bytes([p[12], p[13]])) + MANAGEMENT_LENGTH_ORIGIN != p.len()
            || p[14..19] != [0, 0, 3, 5, 5]
        {
            return Err(err("ranging.management_header"));
        }
        if p[..6] != preset.assignment.cm_mac {
            return Err(err("ranging.cm_mac"));
        }
        if p[6..12] != cmts {
            return Err(err("ranging.cmts_mac"));
        }
        if u16::from_be_bytes([p[20], p[21]]) != preset.assignment.ranging_sid {
            return Err(err("ranging.sid"));
        }
        if p[22] != preset.channel.upstream_channel_id {
            return Err(err("ranging.upstream_channel_id"));
        }
        let count = usize::from(p[19] >> 4) + 1;
        let index = usize::from(p[19] & 15);
        if index >= count || total.replace(count).is_some_and(|old| old != count) {
            return Err(err("ranging.part_count"));
        }
        if let Some(previous) = ordered.get(index) {
            if *previous != p {
                return Err(err("ranging.conflicting_retransmission"));
            }
        } else if index == ordered.len() {
            ordered.push(p);
        } else {
            return Err(err("ranging.missing_part"));
        }
    }
    if total != Some(ordered.len()) {
        return Err(err("ranging.missing_part"));
    }
    let mut coefficients = BTreeMap::new();
    let n = us.waveform().numerology().fft_len();
    let mut status = None;
    for p in ordered {
        let mut tlvs = &p[MESSAGE_HEADER..];
        let mut have_equalizer = false;
        while let Some((&kind, tail)) = tlvs.split_first() {
            let equalizer = matches!(kind, EQ_ADJUST | EQ_SET);
            let width = if equalizer { 2 } else { 1 };
            let size = tail
                .get(..width)
                .ok_or_else(|| err("ranging.tlv_length"))?
                .iter()
                .fold(0usize, |n, &b| (n << 8) + usize::from(b));
            let (v, rest) = tail[width..]
                .split_at_checked(size)
                .ok_or_else(|| err("ranging.tlv_length"))?;
            tlvs = rest;
            if kind == STATUS && (v.len() != 1 || status.replace(v[0]).is_some()) {
                return Err(err("ranging.status"));
            }
            if !equalizer {
                continue;
            }
            have_equalizer = true;
            if kind != if set { EQ_SET } else { EQ_ADJUST } {
                return Err(err("ranging.operation"));
            }
            let range = v.get(..RANGE_BYTES).ok_or_else(|| err("ranging.range"))?;
            let packed = range.iter().fold(0usize, |n, &b| (n << 8) + usize::from(b));
            let first = packed >> INDEX_BITS;
            let last = packed & INDEX_MASK;
            if first > last || last >= n || v.len() != RANGE_BYTES + (last - first + 1) * IQ_BYTES {
                return Err(err("ranging.coefficient_count"));
            }
            for (bin, iq) in (first..=last).zip(v[RANGE_BYTES..].as_chunks::<IQ_BYTES>().0) {
                let value = Iq {
                    re: f64::from(i16::from_be_bytes([iq[0], iq[1]])) / S1_14_SCALE,
                    im: f64::from(i16::from_be_bytes([iq[2], iq[3]])) / S1_14_SCALE,
                };
                if us.excluded().contains(&bin) || coefficients.insert(bin, value).is_some() {
                    return Err(err("ranging.bin_overlap_or_exclusion"));
                }
            }
        }
        if !have_equalizer {
            return Err(err("ranging.missing_range"));
        }
    }
    // July baseline: ranging continues after SET, succeeds after ADJUST. The independent
    // application status on the capture event is still required for both operations.
    if !matches!(status, Some(1 | 3)) || (!set && status != Some(3)) {
        return Err(err("ranging.status"));
    }
    if coefficients.len() != n - us.excluded().len() {
        return Err(err("ranging.incomplete_coverage"));
    }
    Ok(Command {
        epoch: group.epoch_seconds,
        first_packet: group.parts[0].packet,
        last_packet: last_packet.ok_or_else(|| err("ranging.missing_part"))?,
        transaction: group.transaction,
        values: coefficients.into_iter().collect(),
    })
}
