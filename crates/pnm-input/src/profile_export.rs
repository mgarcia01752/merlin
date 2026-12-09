/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Synthetic CM-OSSI I27 Table 80 profile file; §D.2.1.7 range schemes in original order.
use docsis_ofdm_fec::{
    api::*,
    types::{modulation::ModulationAssignment, CaptureTime},
};
use std::{io::Write, path::Path};

/// Default filename identifies the generated profile when the wire format cannot carry provenance.
pub const SYNTHETIC_PROFILE_NAME: &str = "synthetic-cmts-modulation-profile.bin";
const PROFILE_HEADER: &[u8] = b"PNN\x0a\x01\x00";
const RANGE_SCHEME: u8 = 0;
const ONE_PROFILE: u8 = 1;
const PROFILE_PREFIX_BYTES: usize = 3;

/// Encodes an admitted synthetic DPD with an explicitly selected association epoch.
pub fn encode(dpd: &Dpd, epoch: CaptureTime) -> ApiResult<Vec<u8>> {
    if dpd.origin() == ProfileOrigin::Captured {
        return Err(ApiError::new(
            ErrorCode::InvalidInput,
            "Export requires a generated or edited DPD.",
        ));
    }
    let mut data = Vec::new();
    for group in dpd
        .carriers()
        .chunk_by(|a, b| a.carrier_type == b.carrier_type && a.bit_loading == b.bit_loading)
    {
        let item = &group[0];
        if matches!(
            item.carrier_type,
            ProfileCarrierRole::Unknown | ProfileCarrierRole::Reserved
        ) {
            return Err(ApiError::new(
                ErrorCode::InvalidInput,
                "Cannot export an unknown or reserved assignment.",
            ));
        }
        let code = (0..=u8::MAX)
            .find(|code| {
                let candidate = ModulationAssignment::from_code(*code);
                candidate.carrier_type == item.carrier_type
                    && candidate.bit_loading == item.bit_loading
            })
            .ok_or_else(|| {
                ApiError::new(ErrorCode::InvalidInput, "Unsupported carrier assignment.")
            })?;
        let count = u16::try_from(group.len()).map_err(|_| {
            ApiError::new(ErrorCode::ResourceLimit, "Range exceeds OSSI wire width.")
        })?;
        data.extend_from_slice(&[RANGE_SCHEME, code]);
        data.extend_from_slice(&count.to_be_bytes());
    }
    let length = u16::try_from(data.len()).map_err(|_| {
        ApiError::new(
            ErrorCode::ResourceLimit,
            "Encoded profile exceeds its 16-bit length.",
        )
    })?;
    let grid = dpd.grid();
    let mut bytes = PROFILE_HEADER.to_vec();
    bytes.extend_from_slice(&epoch.to_be_bytes());
    bytes.push(dpd.key().channel_id);
    bytes.extend_from_slice(&dpd.key().mac_address);
    bytes.push(ONE_PROFILE);
    bytes.extend_from_slice(&grid.zero_frequency_hz.to_be_bytes());
    bytes.extend_from_slice(&grid.first_subcarrier_index.to_be_bytes());
    let spacing_khz = [SubcarrierSpacing::Khz25, SubcarrierSpacing::Khz50]
        .into_iter()
        .find(|spacing| spacing.frequency_hz() == grid.spacing_hz)
        .ok_or_else(|| {
            ApiError::new(
                ErrorCode::InvalidInput,
                "Unsupported downstream carrier spacing.",
            )
        })?;
    bytes.push((spacing_khz.frequency_hz() / 1000) as u8);
    bytes.extend_from_slice(&((data.len() + PROFILE_PREFIX_BYTES) as u32).to_be_bytes());
    bytes.push(dpd.profile_id().value());
    bytes.extend_from_slice(&length.to_be_bytes());
    bytes.extend(data);
    Ok(bytes)
}

/// Atomically publishes the synthetic profile to a new file in the selected directory.
pub fn save(path: &Path, dpd: &Dpd, epoch: CaptureTime) -> ApiResult<()> {
    let bytes = encode(dpd, epoch)?;
    let io = |e: std::io::Error| ApiError::new(ErrorCode::Io, e.to_string());
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut staged = tempfile::NamedTempFile::new_in(parent).map_err(io)?;
    staged.write_all(&bytes).map_err(io)?;
    staged.as_file().sync_all().map_err(io)?;
    staged.persist_noclobber(path).map_err(|e| io(e.error))?;
    Ok(())
}

/// Checks that a saved editor recipe reproduces the exact embedded profile bytes and selection.
pub fn verify_design(
    design: &CmtsDesign,
    settings: &TransmissionSettings,
    id: u8,
    bytes: &[u8],
) -> ApiResult<()> {
    if design.profile_id != id || encode(&design.build(settings)?.dpd, design.epoch)? != bytes {
        return Err(ApiError::new(
            ErrorCode::InvalidInput,
            "Saved CMTS design differs from the selected embedded DPD.",
        ));
    }
    Ok(())
}
