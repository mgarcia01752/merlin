/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Native header dispatch and evidence-backed measurement metadata.
use super::*;
use crate::{
    upstream::{self, PreEqCapture, PreEqCaptureKind, RxmerCapture, UcdCapture},
    CaptureLoader,
};
use docsis_ofdm_fec::input_format::{detect as representation, json_bytes, InputFormat};
use pnm::pnm::parser::pnm_file_type::{identify, PnmFileKind};
use serde::Deserialize;
use sha2::{Digest, Sha256};

/// Only routing fields are read before the concrete source parser validates all required data.
#[derive(Deserialize)]
struct Hint<'a> {
    pnm_header: Option<Header<'a>>,
    format: Option<&'a str>,
    capture_kind: Option<&'a str>,
    transaction: Option<u64>,
    merlin_rxmer_designer: Option<u32>,
}
/// The existing decoder's JSON rendering separates the prefix and type octet.
#[derive(Deserialize)]
struct Header<'a> {
    file_type: &'a str,
    file_type_version: u8,
}

fn signature(bytes: [u8; 4]) -> Option<MeasurementKind> {
    if bytes == upstream::RXMER_SIGNATURE {
        return Some(MeasurementKind::UpstreamRxmer);
    }
    match identify(bytes)?.kind {
        PnmFileKind::RxMer => Some(MeasurementKind::DownstreamRxmer),
        PnmFileKind::ChannelEstimate => Some(MeasurementKind::ChannelEstimate),
        PnmFileKind::ModulationProfile => Some(MeasurementKind::Profile),
        PnmFileKind::UpstreamPreEqualization => Some(MeasurementKind::AppliedBank),
        PnmFileKind::UpstreamPreEqualizationLastUpdate => Some(MeasurementKind::LastUpdate),
        _ => None,
    }
}

pub(super) fn detect(bytes: &[u8]) -> Result<(MeasurementKind, bool), AdmissionIssue> {
    let unsupported = || {
        AdmissionIssue::new("Unsupported format","file_type","Drop a supported PNM capture, UCD or measured association document. Use File → Open for a saved Workbench.")
    };
    match representation(bytes) {
        InputFormat::JsonText => {
            let hint: Hint = serde_json::from_slice(json_bytes(bytes))
                .map_err(|e| AdmissionIssue::new("Invalid source", "document", e))?;
            let kind = match (hint.format, hint.capture_kind) {
                (Some("merlin.upstream.capture-source"), Some("ucd")) => MeasurementKind::Ucd,
                (Some("merlin.upstream.capture-source"), Some("rxmer")) => {
                    MeasurementKind::UpstreamRxmer
                }
                (Some("merlin.upstream.capture-source"), Some("pre_eq")) => {
                    let cap = PreEqCapture::from_source_json(bytes).map_err(up_error)?;
                    match cap.kind() {
                        PreEqCaptureKind::Applied => MeasurementKind::AppliedBank,
                        PreEqCaptureKind::LastUpdate => MeasurementKind::LastUpdate,
                    }
                }
                (
                    Some(
                        "merlin.upstream.measured-experiment"
                        | "merlin.upstream.derived-measured-experiment",
                    ),
                    _,
                ) => MeasurementKind::MeasuredPlan,
                _ if hint.merlin_rxmer_designer.is_some() => MeasurementKind::DownstreamRxmer,
                _ if hint.transaction.is_some() => MeasurementKind::Ranging,
                _ => {
                    let h = hint.pnm_header.ok_or_else(unsupported)?;
                    let prefix: [u8; 3] = h
                        .file_type
                        .as_bytes()
                        .try_into()
                        .map_err(|_| unsupported())?;
                    signature([prefix[0], prefix[1], prefix[2], h.file_type_version])
                        .ok_or_else(unsupported)?
                }
            };
            Ok((kind, true))
        }
        InputFormat::BinaryPnm => bytes
            .get(..4)
            .and_then(|s| signature(s.try_into().ok()?))
            .map(|kind| (kind, false))
            .ok_or_else(unsupported),
        _ if UcdCapture::from_mac_management(bytes).is_ok() => Ok((MeasurementKind::Ucd, false)),
        _ => Err(unsupported()),
    }
}

pub(super) fn up_error(error: upstream::ApiError) -> AdmissionIssue {
    let field = match &error {
        upstream::ApiError::Capture { field, .. }
        | upstream::ApiError::SourceAssociation { field, .. } => *field,
        upstream::ApiError::Domain(
            docsis_ofdma::PhyError::Association { field }
            | docsis_ofdma::PhyError::InvalidInput { field }
            | docsis_ofdma::PhyError::ResourceLimit { field },
        ) => *field,
        _ => "capture",
    };
    AdmissionIssue::new("Invalid source", field, error)
}

pub(super) fn decode(
    delivery: NamedCapture,
    kind: MeasurementKind,
    json: bool,
) -> Result<MeasurementInput, AdmissionIssue> {
    use MeasurementKind::*;
    let bytes = delivery.bytes();
    let ds_error = |e: docsis_ofdm_fec::api::ApiError| {
        AdmissionIssue::new("Invalid source", "capture", e.message())
    };
    let mut metadata = Identity::default();
    let mut profile = None;
    let mut plan = None;
    let mut digest = None;
    let epoch = match kind {
        Profile => {
            let source = CaptureLoader::profile_capture(&delivery).map_err(ds_error)?;
            let info = source.metadata();
            profile = info.profile_ids.first().copied();
            metadata = Identity::from(&info.key);
            Some(info.header.capture_time)
        }
        ChannelEstimate => {
            let source = CaptureLoader::channel_estimate(&delivery).map_err(ds_error)?;
            metadata = Identity::from(&source.frame().key);
            Some(source.frame().capture_time)
        }
        DownstreamRxmer => {
            let source = if json
                && serde_json::from_slice::<Hint>(json_bytes(bytes))
                    .is_ok_and(|h| h.merlin_rxmer_designer.is_some())
            {
                crate::RxMerDesign::from_bytes(&delivery)
                    .map_err(ds_error)?
                    .materialize()
            } else {
                CaptureLoader::rxmer(&delivery).map_err(ds_error)?
            };
            metadata = Identity::from(&source.frame().key);
            Some(source.frame().capture_time)
        }
        UpstreamRxmer => {
            let cap = if json {
                RxmerCapture::from_source_json(bytes)
            } else {
                RxmerCapture::from_pnm(bytes)
            }
            .map_err(up_error)?;
            let h = cap.header();
            metadata.cm = Some(h.cm_mac);
            metadata.interface = Some((h.if_index, h.ccap_id_raw.clone(), h.rpd_id, h.rpd_port));
            metadata.grid = Some(grid(
                h.subcarrier_zero_hz,
                h.first_active_subcarrier,
                h.subcarrier_spacing_khz,
                cap.raw_readings().len(),
            ));
            digest = Some(cap.original_sha256());
            Some(h.capture_time_epoch_seconds)
        }
        AppliedBank | LastUpdate => {
            let cap = if json {
                PreEqCapture::from_source_json(bytes)
            } else {
                PreEqCapture::from_pnm(bytes)
            }
            .map_err(up_error)?;
            let h = cap.header();
            metadata.cm = Some(h.cm_mac);
            metadata.cmts = Some(h.cmts_mac);
            metadata.channel = Some(h.upstream_channel_id);
            metadata.grid = Some(grid(
                h.subcarrier_zero_hz,
                h.first_active_subcarrier,
                h.subcarrier_spacing_khz,
                cap.coefficients().len(),
            ));
            digest = Some(cap.original_sha256());
            Some(h.capture_time_epoch_seconds)
        }
        Ucd => {
            let cap = if json {
                UcdCapture::from_source_json(bytes)
            } else {
                UcdCapture::from_mac_management(bytes)
            }
            .map_err(up_error)?;
            (metadata.ucd_origin_hz, metadata.ucd_spacing_hz) =
                cap.observed_frequencies().map_err(up_error)?;
            metadata.cmts = Some(cap.header().source);
            metadata.channel = Some(cap.header().upstream_channel_id);
            digest = Some(cap.original_sha256());
            None
        }
        MeasuredPlan => {
            plan = Some(Arc::new(
                MeasuredExperiment::from_json(bytes).map_err(up_error)?,
            ));
            None
        }
        Ranging => Some(upstream::capture_epoch(bytes).map_err(up_error)?),
    };
    if kind.direction() == ProjectDirection::Downstream {
        if let Some(grid) = &metadata.grid {
            use docsis_ofdm_fec::api::SubcarrierSpacing;
            let spacing = [SubcarrierSpacing::Khz25, SubcarrierSpacing::Khz50]
                .into_iter()
                .find(|spacing| spacing.frequency_hz() == grid.spacing_hz)
                .ok_or_else(|| {
                    AdmissionIssue::new(
                        "Invalid numerology",
                        "subcarrier_spacing_hz",
                        "A downstream OFDM grid requires 25 or 50 kHz carrier spacing.",
                    )
                })?;
            let end = usize::from(grid.first_subcarrier_index) + grid.sample_count;
            if end > spacing.fft_samples() as usize {
                return Err(AdmissionIssue::mismatch(
                    "fft_bin_coverage",
                    spacing.fft_samples(),
                    end,
                ));
            }
        }
    }
    Ok(MeasurementInput {
        kind,
        sha256: digest.unwrap_or_else(|| format!("{:x}", Sha256::digest(bytes))),
        delivery,
        identity: metadata,
        epoch,
        profile,
        plan,
    })
}

fn grid(
    zero_frequency_hz: u32,
    first_subcarrier_index: u16,
    khz: u8,
    sample_count: usize,
) -> FrequencyGrid {
    FrequencyGrid {
        zero_frequency_hz,
        first_subcarrier_index,
        spacing_hz: u32::from(khz) * crate::common::constants::HERTZ_PER_KILOHERTZ,
        sample_count,
    }
}
