/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! CCAP-OSSI I18 Table 410, printed p419: synthetic profile and application budgets.
use docsis_ofdma::configuration::Numerology;

pub(crate) const FILE_TYPE: [u8; 4] = [0x50, 0x4e, 0x4e, 0x69];
pub(super) const MAJOR_VERSION: u8 = 2;
pub(super) const MINOR_VERSION: u8 = 0;
pub(super) use pnm::pnm::parser::cmts_us_ofdma_rxmer::HEADER_BYTES;
pub(super) const CCAP_ID_BYTES: usize = 256;
pub(super) const RPD_ID_BYTES: usize = 6;
pub(super) const CM_MAC_BYTES: usize = 6;
pub(super) const SPACING_25_KHZ: u8 = 25;
pub(super) const SPACING_50_KHZ: u8 = 50;

// Application storage budget, independently bounded from a particular FFT mode.
pub(super) const MAX_DATA_BYTES: usize = 4096;
pub(super) const MAX_FILE_BYTES: usize = HEADER_BYTES + MAX_DATA_BYTES;

/// Looks up supported upstream geometry without reconstructing PHY dimensions.
///
/// # Arguments
/// * `spacing_khz` - Original one-octet file spacing, in kHz.
///
/// # Returns
/// The authoritative PHY FFT length, or None for an unsupported file profile.
pub(super) fn fft_len(spacing_khz: u8) -> Option<usize> {
    match spacing_khz {
        SPACING_25_KHZ => Some(Numerology::Khz25.fft_len()),
        SPACING_50_KHZ => Some(Numerology::Khz50.fft_len()),
        _ => None,
    }
}
