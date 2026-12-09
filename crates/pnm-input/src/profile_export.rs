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

/// Encodes an admitted synthetic DPD with an explicitly selected association epoch.
pub fn encode(dpd: &Dpd, epoch: CaptureTime) -> ApiResult<Vec<u8>> {
    encode_profiles(std::slice::from_ref(dpd), epoch)
}

/// Encodes up to eight generated profiles with one identity and physical grid.
pub fn encode_profiles(profiles: &[Dpd], epoch: CaptureTime) -> ApiResult<Vec<u8>> {
    let Some(dpd) = profiles.first() else {
        return Err(ApiError::new(
            ErrorCode::InvalidInput,
            "Select at least one profile.",
        ));
    };
    if profiles.len() > MAX_CMTS_PROFILES {
        return Err(ApiError::new(
            ErrorCode::ResourceLimit,
            "Select at most eight profiles.",
        ));
    }
    let mut records = Vec::new();
    let mut ids = std::collections::BTreeSet::new();
    for profile in profiles {
        if profile.key() != dpd.key() || !ids.insert(profile.profile_id().value()) {
            return Err(ApiError::new(
                ErrorCode::InvalidInput,
                "Profiles must share a channel and have distinct IDs.",
            ));
        }
        append_profile(&mut records, profile)?;
    }
    let grid = dpd.grid();
    let mut bytes = PROFILE_HEADER.to_vec();
    bytes.extend_from_slice(&epoch.to_be_bytes());
    bytes.push(dpd.key().channel_id);
    bytes.extend_from_slice(&dpd.key().mac_address);
    bytes.push(profiles.len() as u8);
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
    bytes.extend_from_slice(&(records.len() as u32).to_be_bytes());
    bytes.extend(records);
    Ok(bytes)
}

fn append_profile(records: &mut Vec<u8>, dpd: &Dpd) -> ApiResult<()> {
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
    records.push(dpd.profile_id().value());
    records.extend_from_slice(&length.to_be_bytes());
    records.extend(data);
    Ok(())
}

/// Atomically publishes the synthetic profile to a new file in the selected directory.
pub fn save(path: &Path, dpd: &Dpd, epoch: CaptureTime) -> ApiResult<()> {
    save_profiles(path, std::slice::from_ref(dpd), epoch)
}

/// Publishes the complete admitted profile catalog without overwriting an existing destination.
pub fn save_profiles(path: &Path, profiles: &[Dpd], epoch: CaptureTime) -> ApiResult<()> {
    let bytes = encode_profiles(profiles, epoch)?;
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
    let profiles = design.build_profiles(settings)?;
    if !profiles
        .iter()
        .any(|profile| profile.profile_id().value() == id)
        || encode_profiles(&profiles, design.epoch)? != bytes
    {
        return Err(ApiError::new(
            ErrorCode::InvalidInput,
            "Saved CMTS design differs from the selected embedded DPD.",
        ));
    }
    Ok(())
}
